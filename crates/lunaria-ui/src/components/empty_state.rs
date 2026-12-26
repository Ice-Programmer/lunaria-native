use gpui_kit::base::v_flex;
use gpui_kit::component::ActiveTheme;
use gpui_kit::{
    AnyElement, App, FontWeight, IntoElement, ParentElement, RenderOnce, SharedString, Styled,
    Window, div,
};

#[derive(IntoElement)]
pub struct EmptyState {
    title: SharedString,
    illustration: Option<AnyElement>,
    description: Option<SharedString>,
    action: Option<AnyElement>,
}

impl EmptyState {
    pub fn new(title: impl Into<SharedString>) -> Self {
        Self {
            title: title.into(),
            illustration: None,
            description: None,
            action: None,
        }
    }

    /// 设置插画
    pub fn illustration(mut self, illustration: impl IntoElement) -> Self {
        self.illustration = Some(illustration.into_any_element());
        self
    }

    /// 设置辅助说明
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// 设置操作按钮
    pub fn action(mut self, action: impl IntoElement) -> Self {
        self.action = Some(action.into_any_element());
        self
    }
}

impl RenderOnce for EmptyState {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        v_flex()
            .size_full()
            .items_center()
            .justify_center()
            .gap_3()
            .children(self.illustration)
            .child(
                v_flex()
                    .w_full()
                    .px_4()
                    .items_center()
                    .gap_1()
                    .child(
                        div()
                            .text_lg()
                            .text_center()
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(self.title),
                    )
                    .children(self.description.map(|description| {
                        div()
                            .text_sm()
                            .text_center()
                            .text_color(cx.theme().muted_foreground)
                            .child(description)
                    })),
            )
            .children(self.action)
    }
}
