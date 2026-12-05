use proc_macro::TokenStream;
use quote::quote;
use syn::{Error, Fields, ItemStruct};

pub(super) fn expand(_args: TokenStream, item: TokenStream) -> syn::Result<TokenStream> {
    let struct_info: ItemStruct = syn::parse(item)?;
    // 获取 struct 名称
    let struct_name = &struct_info.ident;

    // 获取 struct 中字段信息
    let Fields::Named(fields) = &struct_info.fields else {
        return Err(Error::new_spanned(&struct_info, "expected named fields"));
    };

    let initializers = fields.named.iter().map(|field| {
        let field_name = &field.ident;
        let field_type = &field.ty;

        quote! {
            #field_name: <#field_type as lunaria_di::BuildService<C>>::build(cx)?
        }
    });

    let quote = quote! {
        #struct_info

        impl<C: ::lunaria_di::RepositoryResolver> ::lunaria_di::BuildService<C>
            for #struct_name
        {
            fn build(cx: &C) -> ::anyhow::Result<Self> {
                Ok(Self {
                    #(#initializers),*
                })
            }
        }
    };

    Ok(quote.into())
}
