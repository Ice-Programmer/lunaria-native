mod repository;
mod service;
mod view_model;
mod validate;

use proc_macro::TokenStream;

#[proc_macro_attribute]
pub fn service(args: TokenStream, item: TokenStream) -> TokenStream {
    service::expand(args, item).unwrap_or_else(|err| err.into_compile_error().into())
}

#[proc_macro_attribute]
pub fn repository(args: TokenStream, item: TokenStream) -> TokenStream {
    repository::expand(args, item).unwrap_or_else(|err| err.into_compile_error().into())
}

#[proc_macro_attribute]
pub fn view_model(_args: TokenStream, item: TokenStream) -> TokenStream {
    view_model::expand(_args, item).unwrap_or_else(|err| err.into_compile_error().into())
}

#[proc_macro_derive(Validate, attributes(validate))]
pub fn validate(item: TokenStream) -> TokenStream {
    validate::expand(item).unwrap_or_else(|err| err.into_compile_error().into())
}