use crate::pages::character::components::character_sidebar_card::CharacterSidebarCard;
use crate::pages::character::view_model::character_view_model::CharacterViewModel;
use crate::pages::character::windows::create_character_window::CreateCharacterWindow;
use gpui_kit::assets::IconName;
use gpui_kit::base::h_flex;
use gpui_kit::base::input::InputState;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::input::InputEvent;
use gpui_kit::component::list::{List, ListDelegate, ListItem, ListState};
use gpui_kit::component::{ActiveTheme, IndexPath, Sizable, v_flex};
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::{
    App, AppContext, Context, Div, Entity, FontWeight, IntoElement, ParentElement, Render, Styled,
    Task, Window, div, px,
};
use lunaria_i18n::{i18n_text, keys};
use lunaria_ui::components::custom_input::CustomInput;
use lunaria_ui::extensions::input_18n::InputI18nExt;
use lunaria_ui::extensions::list_search::ListSearchExt;

pub struct CharacterSidebar {
    search_input: Entity<InputState>,
    character_list: Entity<ListState<CharacterListDelegate>>,
    view_model: Entity<CharacterViewModel>,
}

impl CharacterSidebar {
    pub fn new(
        cx: &mut Context<Self>,
        window: &mut Window,
        view_model: Entity<CharacterViewModel>,
    ) -> Self {
        CharacterViewModel::subscribe(&view_model, cx);

        let search_input = cx.new(|cx| {
            InputState::new(window, cx).placeholder_i18n(
                keys::editor::character_page::SEARCH_PLACEHOLDER,
                "搜索角色",
                window,
                cx,
            )
        });

        let character_list = cx.new(|cx| {
            let delegate =
                CharacterListDelegate::new(view_model.clone(), &search_input, window, cx);

            ListState::new(delegate, window, cx)
                .searchable(false)
                .selectable(false)
        });

        Self {
            search_input,
            character_list,
            view_model,
        }
    }

    fn render_title(&self, cx: &mut Context<Self>) -> Div {
        let vm = self.view_model.read(cx);

        h_flex()
            .justify_between()
            .child(
                h_flex()
                    .gap_2()
                    .child(
                        div()
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(i18n_text!(keys::editor::menu::CHARACTER, "角色")),
                    )
                    .child(
                        div()
                            .text_xs()
                            .items_end()
                            .text_color(cx.theme().muted_foreground)
                            .child(vm.get_total().to_string()),
                    ),
            )
            .child(
                Button::new("open-create-character")
                    .ghost()
                    .small()
                    .icon(IconName::Plus)
                    .on_click(cx.listener(|this, _, _, cx| {
                        CreateCharacterWindow::open(cx, this.view_model.clone());
                    })),
            )
    }

    fn render_search(&self, _cx: &mut Context<Self>) -> impl IntoElement {
        CustomInput::new(&self.search_input)
            .id("search-character")
            .prefix(IconName::Search)
            .w_full()
    }
}

impl Render for CharacterSidebar {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        v_flex()
            .px_4()
            .pt_4()
            .size_full()
            .border_l_1()
            .border_r_1()
            .border_color(cx.theme().sidebar_border)
            .bg(cx.theme().sidebar)
            .gap_2()
            .child(self.render_title(cx))
            .child(self.render_search(cx))
            .child(
                List::new(&self.character_list)
                    .w_full()
                    .scrollbar_visible(true),
            )
    }
}

struct CharacterListDelegate {
    view_model: Entity<CharacterViewModel>,
}

impl CharacterListDelegate {
    fn new(
        view_model: Entity<CharacterViewModel>,
        search_input: &Entity<InputState>,
        window: &mut Window,
        cx: &mut Context<ListState<Self>>,
    ) -> Self {
        cx.subscribe_in(search_input, window, |list, input, event, window, cx| {
            if let InputEvent::Change = event {
                let query = input.read(cx).value();
                list.set_query(&query, window, cx);
            }
        })
        .detach();

        Self { view_model }
    }
}

impl ListDelegate for CharacterListDelegate {
    type Item = ListItem;

    fn perform_search(
        &mut self,
        query: &str,
        _: &mut Window,
        cx: &mut Context<ListState<Self>>,
    ) -> Task<()> {
        self.view_model
            .perform_search(query, cx, CharacterViewModel::set_query)
    }

    fn items_count(&self, _section: usize, cx: &App) -> usize {
        self.view_model.read(cx).filtered_characters().count()
    }

    fn render_item(
        &mut self,
        ix: IndexPath,
        _window: &mut Window,
        cx: &mut Context<ListState<Self>>,
    ) -> Option<Self::Item> {
        let vm = self.view_model.read(cx);
        let character = vm.filtered_characters().nth(ix.row)?.clone();
        let has_selected = vm
            .current_character()
            .is_some_and(|selected| selected.character_code == character.character_code);

        Some(
            ListItem::new(format!("character-item-{}", character.character_code))
                .w_full()
                .p_0()
                .rounded_md()
                .child(
                    div()
                        .relative()
                        .px(px(8.))
                        .py_2()
                        .rounded_md()
                        .child(CharacterSidebarCard::new(character.clone()))
                        .when(has_selected, |item| {
                            item.bg(cx.theme().sidebar_accent).child(
                                div()
                                    .absolute()
                                    .left_0()
                                    .top_2()
                                    .bottom_2()
                                    .w(px(2.))
                                    .rounded_full()
                                    .bg(cx.theme().primary),
                            )
                        }),
                )
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.delegate().view_model.update(cx, |vm, cx| {
                        vm.select_character(character.clone(), cx);
                    });

                    cx.notify();
                })),
        )
    }

    fn render_empty(
        &mut self,
        _window: &mut Window,
        _cx: &mut Context<ListState<Self>>,
    ) -> impl IntoElement {
        div()
    }

    fn loading(&self, cx: &App) -> bool {
        self.view_model.read(cx).is_loading()
    }

    fn set_selected_index(
        &mut self,
        _ix: Option<IndexPath>,
        _window: &mut Window,
        _cx: &mut Context<ListState<Self>>,
    ) {
    }
}
