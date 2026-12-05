use gpui_kit::{App, Global, SharedString};

#[derive(Clone, Debug)]
pub struct LocaleState {
    pub locale: String,
}

impl Global for LocaleState {}

pub fn init(locale: &str, cx: &mut App) {
    gpui_kit::component::set_locale(locale);

    cx.set_global(LocaleState {
        locale: locale.to_owned(),
    });
}

pub fn set_locale(locale: &str, cx: &mut App) {
    if cx.global::<LocaleState>().locale == locale {
        return;
    }

    gpui_kit::component::set_locale(locale);

    cx.global_mut::<LocaleState>().locale = locale.to_owned();
    cx.refresh_windows();
}

pub fn i18n_text(key: &str, default_text: &str) -> SharedString {
    lunaria_i18n::i18n_text(key, default_text).into()
}

pub fn i18n_text_with_args(key: &str, default_text: &str, args: &[(&str, String)]) -> SharedString {
    lunaria_i18n::i18n_text_with_args(key, default_text, args).into()
}

#[macro_export]
macro_rules! i18n_text {
    ($key:expr, $default_text:expr $(,)?) => {
        $crate::i18n::locale::i18n_text($key, $default_text)
    };

    (
        $key:expr,
        $default_text:expr,
        $($name:ident = $value:expr),+
        $(,)?
    ) => {
        $crate::i18n::locale::i18n_text_with_args(
            $key,
            $default_text,
            &[
                $(
                    (stringify!($name), ($value).to_string())
                ),+
            ],
        )
    };
}
