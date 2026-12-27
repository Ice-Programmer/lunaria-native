use crate::pages::character::view_model::character_sprite_view_model::CharacterSpriteViewModel;
use crate::pages::character::windows::create_character_sprite_window::CreateCharacterSpriteWindow;
use gpui_kit::assets::IconName;
use gpui_kit::base::h_flex;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::separator::Separator;
use gpui_kit::component::tab::{Tab, TabBar};
use gpui_kit::component::{ActiveTheme, Sizable};
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::{
    Context, Div, Entity, FontWeight, InteractiveElement, IntoElement, ParentElement, Render,
    Styled, Window, div,
};
use lunaria_core::character_sprite_set::vo::CharacterSpriteSetVO;
use lunaria_i18n::{i18n_text, keys};

pub struct CharacterSpriteToolbar {
    sprite_view_model: Entity<CharacterSpriteViewModel>,
}

impl CharacterSpriteToolbar {
    pub fn new(sprite_view_model: Entity<CharacterSpriteViewModel>) -> Self {
        Self { sprite_view_model }
    }

    fn render_tab(&self, sprite_vo: &CharacterSpriteSetVO, cx: &Context<Self>) -> Tab {
        let vm = self.sprite_view_model.read(cx);

        Tab::new().group("sprite-tab").child(
            div()
                .text_sm()
                .when_else(
                    vm.selected_sprite_set().id == sprite_vo.id,
                    |tab| {
                        tab.font_weight(FontWeight::BOLD)
                            .text_color(cx.theme().primary)
                    },
                    |tab| {
                        tab.font_weight(FontWeight::NORMAL)
                            .text_color(cx.theme().muted_foreground)
                            .group_hover("sprite-tab", |s| s.text_color(cx.theme().foreground))
                    },
                )
                .child(sprite_vo.set_name.clone()),
        )
    }

    fn render_tabs(&self, cx: &Context<Self>) -> TabBar {
        let vm = self.sprite_view_model.read(cx);

        TabBar::new("character-sprite-toolbar")
            .underline()
            .bg(cx.theme().background)
            .selected_index(vm.selected_index())
            .children(
                vm.sprite_set_list()
                    .iter()
                    .enumerate()
                    .map(|(_, sprite_vo)| self.render_tab(sprite_vo, cx)),
            )
            .on_click(cx.listener(|this, index: &usize, _, cx| {
                this.sprite_view_model.update(cx, |vm, cx| {
                    vm.choose_sprite_set(*index, cx);
                });
            }))
            .last_empty_space(div().hidden())
            .suffix(
                Button::new("add-sprite-set")
                    .ghost()
                    .ml_2()
                    .small()
                    .icon(IconName::Plus)
                    .tooltip(i18n_text!(
                        keys::editor::character_page::sprite::CREATE_SPRITE_SET,
                        "新建立绘组"
                    ))
                    .on_click(cx.listener(|this, _, _, cx| {
                        CreateCharacterSpriteWindow::open(cx, this.sprite_view_model.clone());
                    })),
            )
    }

    fn render_actions(&self, _cx: &Context<Self>) -> Div {
        h_flex()
            .flex_shrink_0()
            .ml_2()
            .gap_1()
            .child(
                Button::new("search-variants")
                    .ghost()
                    .small()
                    .icon(IconName::Search)
                    .tooltip(i18n_text!(
                        keys::editor::character_page::sprite::SEARCH_VARIANTS,
                        "搜索差分"
                    )),
            )
            .child(
                Button::new("grid-view")
                    .ghost()
                    .small()
                    .icon(IconName::LayoutGrid)
                    .tooltip(i18n_text!(
                        keys::editor::character_page::sprite::GRID_VIEW,
                        "列表视图"
                    )),
            )
            .child(
                Button::new("list-view")
                    .ghost()
                    .small()
                    .icon(IconName::List)
                    .tooltip(i18n_text!(
                        keys::editor::character_page::sprite::LIST_VIEW,
                        "列表视图"
                    )),
            )
            .child(Separator::vertical().h_4().mx_1())
            .child(
                Button::new("add-variant")
                    .small()
                    .primary()
                    .icon(IconName::Plus)
                    .label(i18n_text!(
                        keys::editor::character_page::sprite::ADD_VARIANT,
                        "添加差分"
                    )),
            )
            .child(
                Button::new("more-actions")
                    .ghost()
                    .small()
                    .icon(IconName::Ellipsis)
                    .tooltip(i18n_text!(
                        keys::editor::character_page::sprite::MORE_ACTIONS,
                        "更多操作"
                    )),
            )
    }
}

impl Render for CharacterSpriteToolbar {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        h_flex()
            .relative()
            .pl_4()
            .pr_2()
            .w_full()
            .min_w_0()
            .child(
                div()
                    .absolute()
                    .inset_0()
                    .border_b_1()
                    .border_color(cx.theme().border),
            )
            .bg(cx.theme().background)
            .child(self.render_tabs(cx))
            .child(div().flex_1())
            .child(self.render_actions(cx))
    }
}
