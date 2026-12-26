use super::components::LaunchSidebar;
use super::router::{LauncherRoute, LauncherRouter};
use gpui_kit::base::h_flex;
use gpui_kit::*;
use lunaria_i18n::{i18n_text, keys};
use lunaria_ui::window::custom_window;
use lunaria_ui::window::custom_window::WindowConfig;

const LAUNCHER_WIDTH: f32 = 740.0;
const LAUNCHER_HEIGHT: f32 = 540.0;
const LAUNCHER_MIN_WIDTH: f32 = LAUNCHER_WIDTH;
const LAUNCHER_MIN_HEIGHT: f32 = 400.0;

const LAUNCHER_SIDEBAR_WIDTH: f32 = 200.0;

pub struct LaunchWindow {
    current_route: LauncherRoute,
    current_view: AnyView,
    _route_subscription: Subscription,
}

impl LaunchWindow {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let current_route = LauncherRouter::current(cx);
        let current_view = current_route.build(window, cx);

        let route_subscription =
            cx.observe_global_in::<LauncherRouter>(window, |this, window, cx| {
                let next_route = LauncherRouter::current(cx);

                if this.current_route == next_route {
                    return;
                }

                window.blur(cx);

                this.current_view = next_route.build(window, cx);
                this.current_route = next_route;

                cx.notify();
            });

        Self {
            current_route,
            current_view,
            _route_subscription: route_subscription,
        }
    }

    pub fn open(cx: &mut App) {
        custom_window::open(
            (),
            WindowConfig {
                title: Some(i18n_text!(keys::launcher::TITLE, "欢迎使用 Lunaria").into()),
                size: size(px(LAUNCHER_WIDTH), px(LAUNCHER_HEIGHT)),
                min_size: Some(size(px(LAUNCHER_MIN_WIDTH), px(LAUNCHER_MIN_HEIGHT))),
                ..Default::default()
            },
            cx,
            Self::new,
        )
    }
}

impl Render for LaunchWindow {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        h_flex()
            .relative()
            .size_full()
            .child(
                div()
                    .w(px(LAUNCHER_SIDEBAR_WIDTH))
                    .h_full()
                    .flex_shrink_0()
                    .child(LaunchSidebar::new()),
            )
            .child(div().flex_1().h_full().child(self.current_view.clone()))
    }
}
