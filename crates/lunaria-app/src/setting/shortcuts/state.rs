use gpui_kit::Global;
use lunaria_core::settings::shortcuts::model::ShortcutOverrides;

#[derive(Default)]
pub struct ShortcutState {
    pub undo_reset: Option<ShortcutOverrides>,
    pub saving: bool,
}

impl Global for ShortcutState {}
