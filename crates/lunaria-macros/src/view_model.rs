use proc_macro::TokenStream;
use syn::ItemStruct;

pub(super) fn expand(_args: TokenStream, item: TokenStream) -> syn::Result<TokenStream> {
    let input: ItemStruct = syn::parse(item)?;
    let name = &input.ident;

    let quote = quote::quote! {
        #input

        impl #name {
            // 普通订阅
            pub fn subscribe<T: 'static>(
                view_model: &::gpui_kit::Entity<Self>,
                cx: &mut ::gpui_kit::Context<T>,
            ) {
                Self::subscribe_with(view_model, cx, |_, _, _| {});
            }

            // 带回调的订阅
            pub fn subscribe_with<T: 'static>(
                view_model: &::gpui_kit::Entity<Self>,
                cx: &mut ::gpui_kit::Context<T>,
                mut callback: impl FnMut(
                    &mut T,
                    ::gpui_kit::Entity<Self>,
                    &mut ::gpui_kit::Context<T>,
                ) + 'static,
            ) {
                cx.observe(view_model, move |this, vm, cx| {
                    callback(this, vm, cx);
                    cx.notify();
                }).detach();
            }
        }
    };

    Ok(quote.into())
}
