use gpui_kit::{Context, Entity};

pub fn observe_view<V: 'static, M: 'static>(model: &Entity<M>, cx: &mut Context<V>) {
    cx.observe(model, |_, _, cx| cx.notify()).detach();
}
