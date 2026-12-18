#[cfg(debug_assertions)]
mod dev;
pub mod init;
mod launcher;
mod platform;

#[cfg(debug_assertions)]
use crate::dev::router;
#[cfg(target_os = "macos")]
use crate::init::macos::init_macos_config;
use crate::init::router::init_app_router;
use crate::launcher::launcher_window::LaunchWindow;
use gpui_kit::assets::AllAssets;
use gpui_kit::*;
use lunaria_app::app_services::AppServices;
use lunaria_app::setting::shortcuts::bindings::init_bindings;
use lunaria_app::setting::shortcuts::state::ShortcutState;
use lunaria_core::settings::language::service::LanguageService;
use lunaria_core::settings::shortcuts::service::ShortcutService;
use lunaria_database::bootstrap::init_services;
use lunaria_settings::settings_window;
use lunaria_ui::ThemeManager;

#[tokio::main]
async fn main() {
    let container = init_services()
        .await
        .expect("Failed to initialize Lunaria services");

    let app_services = AppServices::new(container);

    let init_language = app_services
        .service::<LanguageService>()
        .expect("failed to resolve language service")
        .current()
        .await;

    let shortcut_items = app_services
        .service::<ShortcutService>()
        .expect("failed to resolve shortcut service")
        .list()
        .await
        .expect("Failed to load shortcut list");

    let app = application().with_assets(AllAssets);

    app.on_reopen(|cx| {
        cx.spawn(async move |cx| {
            cx.update(|cx| {
                if cx.windows().is_empty() {
                    LaunchWindow::open(cx);
                }
            });
        })
        .detach();
    });

    app.run(move |cx| {
        lunaria_ui::i18n::locale::init(init_language.locale(), cx);

        init(cx);

        platform::set_application_icon();

        // init theme
        ThemeManager::init(cx).expect("Failed to initialize Lunaria themes");

        cx.set_global(app_services);
        cx.set_global(ShortcutState::default());

        // init global shortcut listener
        init_bindings(&shortcut_items, settings_window::open_settings, cx);

        #[cfg(target_os = "macos")]
        init_macos_config(cx);

        init_app_router(cx);

        cx.spawn(async move |cx| {
            cx.update(|cx| {
                LaunchWindow::open(cx);

                #[cfg(debug_assertions)]
                cx.defer(router::apply_dev_startup_router);
            });
        })
        .detach();
    });
}
