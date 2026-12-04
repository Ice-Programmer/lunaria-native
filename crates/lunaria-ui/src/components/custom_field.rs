use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonCustomVariant, ButtonVariants};
use gpui_kit::component::form::Field;
use gpui_kit::component::{ActiveTheme, Sizable, h_flex};
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::{IntoElement, ParentElement, SharedString, Styled, div};

#[derive(Default)]
pub struct CustomField {
    label: Option<SharedString>,
    tooltip: Option<SharedString>,
    required: bool,
}

impl CustomField {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn required(mut self, required: bool) -> Self {
        self.required = required;
        self
    }

    pub fn tooltip(mut self, tooltip: impl Into<SharedString>) -> Self {
        self.tooltip = Some(tooltip.into());
        self
    }

    pub fn child(self, input: impl IntoElement) -> Field {
        let label_text = self.label;
        let required = self.required;

        Field::new()
            .required(required && self.tooltip.is_none())
            .when_some(label_text.clone(), |field, text| field.label(text))
            .when_some(self.tooltip, |field, tooltip| {
                field.label_fn(move |_, cx| {
                    h_flex()
                        .items_center()
                        .gap_2()
                        .children(label_text.clone())
                        .when(required, |row| {
                            row.child(div().text_color(cx.theme().danger).child("*"))
                        })
                        .child(
                            Button::new("field-help")
                                .xsmall()
                                .text()
                                .icon(IconName::CircleQuestionMark)
                                .tooltip(tooltip.clone()),
                        )
                })
            })
            .child(input)
    }
}
