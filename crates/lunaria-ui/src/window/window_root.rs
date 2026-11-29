use gpui_fps::fps_monitor;
use gpui_kit::component::Root;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

struct WindowContent {
    view: AnyView,
    show_fps: bool,
    overlay: Option<AnyView>,
}

pub fn create_window_root(
    view: impl Into<AnyView>,
    window: &mut Window,
    cx: &mut App,
) -> Entity<Root> {
    let show_fps =
        std::env::var("LUNARIA_FPS").map_or(cfg!(debug_assertions), |value| value == "1");
    create_window_root_with_fps(view, show_fps, window, cx)
}

pub fn create_window_root_with_fps(
    view: impl Into<AnyView>,
    show_fps: bool,
    window: &mut Window,
    cx: &mut App,
) -> Entity<Root> {
    let content = cx.new(|_| WindowContent {
        view: view.into(),
        show_fps,
        overlay: None,
    });
    cx.new(|cx| Root::new(content, window, cx))
}

pub fn get_or_insert_overlay<V: Render + 'static>(
    window: &Window,
    cx: &mut App,
    build: impl FnOnce(&mut Context<V>) -> V,
) -> Option<Entity<V>> {
    let root = window.root::<Root>().flatten()?;
    let content = root
        .read(cx)
        .view()
        .clone()
        .downcast::<WindowContent>()
        .ok()?;

    Some(content.update(cx, |content, cx| {
        if let Some(existing) = content
            .overlay
            .clone()
            .and_then(|view| view.downcast::<V>().ok())
        {
            return existing;
        }

        let overlay = cx.new(build);
        content.overlay = Some(overlay.clone().into());
        cx.notify();
        overlay
    }))
}

impl Render for WindowContent {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .relative()
            .size_full()
            .child(self.view.clone())
            .when(self.show_fps, |layout| {
                layout.child(fps_monitor(window, cx).anchor(Anchor::BottomRight))
            })
            .when_some(self.overlay.clone(), |layout, overlay| {
                layout.child(deferred(overlay).with_priority(1))
            })
            .children(Root::render_notification_layer(window, cx))
            .children(Root::render_dialog_layer(window, cx))
    }
}
