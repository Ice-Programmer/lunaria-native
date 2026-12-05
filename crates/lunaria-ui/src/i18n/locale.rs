use gpui_kit::{App, Global};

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
