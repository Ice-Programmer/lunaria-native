use gpui_kit::component::WindowExt;
use gpui_kit::{Context, Window};
use lunaria_app::app_services::AppServices;
use lunaria_core::character_sprite_set::dto::CreateCharacterSpriteSetDTO;
use lunaria_core::character_sprite_set::service::CharacterSpriteSetService;
use lunaria_core::character_sprite_set::vo::CharacterSpriteSetVO;
use lunaria_macros::view_model;
use lunaria_ui::components::custom_notification::Notification;

#[view_model]
pub struct CharacterSpriteViewModel {
    sprite_set_list: Vec<CharacterSpriteSetVO>,
    selected_sprite_set_id: Option<i64>,
    loading: bool,
    creating: bool,
    character_id: Option<i64>,
    sprite_set_service: CharacterSpriteSetService,
}

impl CharacterSpriteViewModel {
    pub fn new(cx: &mut Context<Self>) -> Self {
        Self {
            sprite_set_list: Vec::new(),
            loading: false,
            creating: false,
            character_id: None,
            selected_sprite_set_id: None,
            sprite_set_service: AppServices::require_service(cx),
        }
    }

    pub fn sprite_set_list(&self) -> &Vec<CharacterSpriteSetVO> {
        &self.sprite_set_list
    }

    pub fn get_sprite_total(&self) -> usize {
        self.sprite_set_list.len()
    }

    pub fn get_character_id(&self) -> Option<i64> {
        self.character_id
    }

    pub fn loading(&self) -> bool {
        self.loading
    }

    pub fn selected_index(&self) -> usize {
        self.sprite_set_list
            .iter()
            .position(|set| Some(set.id) == self.selected_sprite_set_id)
            .unwrap_or(0)
    }

    pub fn selected_sprite_set(&self) -> &CharacterSpriteSetVO {
        &self.sprite_set_list[self.selected_index()]
    }

    pub fn choose_sprite_set(&mut self, index: usize, cx: &mut Context<Self>) {
        let Some(sprite_set) = self.sprite_set_list.get(index) else {
            return;
        };

        // 已经选中，直接返回
        if self.selected_sprite_set_id == Some(sprite_set.id) {
            return;
        }

        // 更新选中的立绘组
        self.selected_sprite_set_id = Some(sprite_set.id);
        cx.notify();
    }

    pub fn set_character_id(&mut self, character_id: Option<i64>, cx: &mut Context<Self>) {
        if self.character_id == character_id {
            return;
        }

        self.character_id = character_id;
        self.sprite_set_list.clear();
        self.loading = false;
        cx.notify();

        self.list_sprite_set(cx);
    }

    pub fn create_character_sprite_set(
        &mut self,
        dto: CreateCharacterSpriteSetDTO,
        window: &Window,
        cx: &mut Context<Self>,
    ) {
        if self.creating {
            return;
        }

        self.creating = true;
        cx.notify();

        let service = self.sprite_set_service.clone();
        let window_handle = window.window_handle();

        AppServices::run_future(
            cx,
            async move { service.create(dto).await },
            move |vm, result, cx| {
                vm.creating = false;
                cx.notify();

                match result {
                    Ok(()) => {
                        vm.list_sprite_set(cx);

                        // 关闭窗口
                        let _ = window_handle.update(cx, |_, window, _| {
                            window.remove_window();
                        });
                    }
                    Err(message) => {
                        let _ = window_handle.update(cx, |_, window, cx| {
                            window.push_notification(Notification::error(message), cx);
                        });
                    }
                }
            },
        )
    }

    pub fn list_sprite_set(&mut self, cx: &mut Context<Self>) {
        if self.loading {
            return;
        }

        // 未选中角色
        let Some(character_id) = self.character_id else {
            return;
        };

        self.loading = true;
        cx.notify();

        let service = self.sprite_set_service.clone();

        AppServices::run_future(
            cx,
            async move { service.list(character_id).await },
            move |vm, result, cx| {
                // 已切换角色，忽略本次查询结果
                if vm.character_id != Some(character_id) {
                    return;
                }

                vm.loading = false;

                match result {
                    Ok(sets) => {
                        vm.sprite_set_list = sets;
                        vm.selected_sprite_set_id = vm
                            .sprite_set_list
                            .get(vm.selected_index())
                            .map(|set| set.id);
                    }
                    Err(message) => {
                        let entity_id = cx.entity_id();
                        cx.with_window(entity_id, |window, cx| {
                            window.push_notification(Notification::error(message), cx);
                        });
                    }
                }

                cx.notify();
            },
        );
    }
}
