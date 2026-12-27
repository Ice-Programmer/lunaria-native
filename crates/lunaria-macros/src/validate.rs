use proc_macro::TokenStream;
use quote::quote;
use syn::punctuated::Punctuated;
use syn::{Error, Expr, Fields, Ident, ItemStruct, LitInt, Meta, Path, Stmt, Token};

pub(super) fn expand(item: TokenStream) -> syn::Result<TokenStream> {
    let struct_info: ItemStruct = syn::parse(item)?;

    let struct_name = &struct_info.ident;
    let (impl_generics, ty_generics, where_clause) = struct_info.generics.split_for_impl();

    let Fields::Named(fields) = &struct_info.fields else {
        return Err(syn::Error::new_spanned(
            &struct_info,
            "expected named fields",
        ));
    };

    let mut validator_list = Vec::new();

    for field in &fields.named {
        let field_name = field.ident.as_ref().unwrap();

        let mut label = None;
        let mut rules = Vec::new();

        // 获取名称和校验规则
        for attr in &field.attrs {
            if !attr.path().is_ident("validate") {
                continue;
            }

            // 根据逗号拆解规则
            let args = attr.parse_args_with(Punctuated::<Meta, Token![,]>::parse_terminated)?;

            for arg in args {
                match arg {
                    Meta::NameValue(arg) if arg.path.is_ident("label") => {
                        if label.is_some() {
                            return Err(Error::new_spanned(arg, "duplicate label"));
                        }

                        label = Some(arg.value);
                    }
                    Meta::NameValue(arg) => {
                        return Err(Error::new_spanned(arg, "expected label = ..."));
                    }
                    rule => rules.push(rule),
                }
            }
        }

        // 生成字段校验语句
        for rule in &rules {
            validator_list.push(build_validator(field_name, label.as_ref(), rule)?);
        }
    }

    let quote = quote! {
        impl #impl_generics #struct_name #ty_generics #where_clause {
            pub fn validate(&self) -> ::anyhow::Result<()> {
                #(#validator_list)*
                Ok(())
            }
        }
    };

    Ok(quote.into())
}

fn build_validator(field_name: &Ident, label: Option<&Expr>, rule: &Meta) -> syn::Result<Stmt> {
    let rule_name = rule.path().require_ident()?.to_string();

    let mut message = None;
    let mut validator = None;
    let mut min = None;
    let mut max = None;

    // 获取校验规则中的参数
    if let Meta::List(list) = rule {
        list.parse_nested_meta(|arg| {
            let arg_name = arg.path.get_ident().map(Ident::to_string);

            match (rule_name.as_str(), arg_name.as_deref()) {
                (_, Some("message")) if message.is_none() => {
                    message = Some(arg.value()?.parse::<Path>()?);
                }
                ("length", Some("min")) if min.is_none() => {
                    let value: LitInt = arg.value()?.parse()?;
                    min = Some(value.base10_parse::<usize>()?);
                }
                ("length", Some("max")) if max.is_none() => {
                    let value: LitInt = arg.value()?.parse()?;
                    max = Some(value.base10_parse::<usize>()?);
                }
                ("custom", Some("validator")) if validator.is_none() => {
                    validator = Some(arg.value()?.parse::<Path>()?);
                }
                _ => return Err(arg.error("unknown or duplicate validation argument")),
            }

            Ok(())
        })?;
    }

    // 生成校验失败条件和默认错误信息
    let (invalid, default_key, default_text) = match rule_name.as_str() {
        "not_empty" => (
            quote! { self.#field_name.is_empty() },
            "error.required",
            "%{field}不能为空",
        ),

        "not_blank" => (
            quote! { self.#field_name.trim().is_empty() },
            "error.required",
            "%{field}不能为空",
        ),

        "length" => {
            let length = quote! { self.#field_name.chars().count() };

            match (min, max) {
                (Some(min), Some(max)) if min > max => {
                    return Err(Error::new_spanned(rule, "min must not exceed max"));
                }

                // 固定长度
                (Some(min), Some(max)) if min == max => (
                    quote! { #length != #min },
                    "error.exact_length",
                    "%{field}长度必须为 %{length} 个字符",
                ),

                // 长度范围
                (Some(min), Some(max)) => (
                    quote! { !(#min..=#max).contains(&#length) },
                    "error.length_range",
                    "%{field}长度应为 %{min} 至 %{max} 个字符",
                ),

                // 最小长度
                (Some(min), None) => (
                    quote! { #length < #min },
                    "error.min_length",
                    "%{field}不能少于 %{min} 个字符",
                ),

                // 最大长度
                (None, Some(max)) => (
                    quote! { #length > #max },
                    "error.max_length",
                    "%{field}不能超过 %{max} 个字符",
                ),

                (None, None) => {
                    return Err(Error::new_spanned(rule, "length requires min or max"));
                }
            }
        }

        "custom" => {
            let Some(validator) = validator else {
                return Err(Error::new_spanned(
                    rule,
                    "custom requires a validator function",
                ));
            };

            (
                quote! { !#validator(&self.#field_name) },
                "error.invalid_value",
                "%{field}格式不正确",
            )
        }

        _ => return Err(Error::new_spanned(rule, "unknown validation rule")),
    };

    // 获取字段显示名称，默认使用字段名
    let field_label = match label {
        Some(key) => quote! {
            ::lunaria_i18n::i18n_text!(#key, stringify!(#field_name))
        },
        None => quote! {
            stringify!(#field_name)
        },
    };

    // 获取错误信息，优先使用自定义 message
    let message_key = match message {
        Some(key) => quote! { #key },
        None => quote! { #default_key },
    };

    // 组装国际化参数
    let mut args = vec![quote! { field = #field_label }];

    if let Some(value) = min {
        args.push(quote! { min = #value });

        if max == Some(value) {
            args.push(quote! { length = #value });
        }
    }

    if let Some(value) = max {
        args.push(quote! { max = #value });
    }

    // 生成校验语句
    let quote = quote! {
        if #invalid {
            ::anyhow::bail!(
                ::lunaria_i18n::i18n_text!(
                    #message_key,
                    #default_text,
                    #(#args),*
                )
            );
        }
    };

    syn::parse2(quote)
}
