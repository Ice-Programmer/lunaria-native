use gpui_kit::{App, Menu, MenuItem};
use lunaria_app::setting::shortcuts::bindings::Quit;
use lunaria_i18n::{i18n_text, keys};

pub(crate) fn init_macos_config(cx: &mut App) {

    let quit = i18n_text!(keys::common::QUIT_LUNARIA, "退出 Lunaria");
    cx.set_menus([Menu::new("Lunaria").items([MenuItem::action(quit, Quit)])]);

    cx.activate(true);
}
