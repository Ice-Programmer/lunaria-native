use gpui_kit::component::WindowExt;
use gpui_kit::{Context, Window};
use lunaria_app::app_services::AppServices;
use lunaria_core::character::dto::CreateCharacterDTO;
use lunaria_core::character::service::CharacterService;
use lunaria_core::character::vo::CharacterVO;
use lunaria_macros::view_model;
use lunaria_ui::components::custom_notification::Notification;
use lunaria_ui::components::image_cropper::image_cropper_state::ImageCropperState;

#[view_model]
pub struct CharacterViewModel {
    character_list: Vec<CharacterVO>,
    query: String,
    loading: bool,
    creating: bool,
    selected_character: Option<CharacterVO>,
    character_service: CharacterService,
}

impl CharacterViewModel {
    pub fn new(cx: &mut Context<Self>) -> Self {
        Self {
            character_list: Vec::new(),
            query: String::new(),
            loading: false,
            creating: false,
            selected_character: None,
            character_service: AppServices::require_service(cx),
        }
    }

    fn set_loading(&mut self, cx: &mut Context<Self>, loading: bool) {
        self.loading = loading;
        cx.notify();
    }

    fn set_creating(&mut self, cx: &mut Context<Self>, creating: bool) {
        self.creating = creating;
        cx.notify();
    }

    pub fn is_loading(&self) -> bool {
        self.loading
    }

    pub fn is_creating(&self) -> bool {
        self.creating
    }

    pub fn get_total(&self) -> usize {
        self.character_list.len()
    }

    pub fn current_character(&self) -> Option<&CharacterVO> {
        self.selected_character.as_ref()
    }

    pub fn select_character(&mut self, character: CharacterVO, cx: &mut Context<Self>) {
        self.selected_character = Some(character);
        cx.notify();
    }

    pub fn set_query(&mut self, query: &str, cx: &mut Context<Self>) {
        let query = query.trim().to_lowercase();
        if self.query == query {
            return;
        }

        self.query = query;
        cx.notify();
    }

    pub fn filtered_characters(&self) -> impl Iterator<Item = &CharacterVO> {
        let query = self.query.as_str();

        self.character_list.iter().filter(move |character| {
            query.is_empty()
                || character.character_name.to_lowercase().contains(query)
                || character.character_code.to_lowercase().contains(query)
        })
    }

    pub fn create_character(
        &mut self,
        form: CreateCharacterForm,
        window: &Window,
        cx: &mut Context<Self>,
    ) {
        if self.creating {
            return;
        }

        self.set_creating(cx, true);

        let service = self.character_service.clone();
        let window_handle = window.window_handle();

        let avatar_crop = form.avatar_crop;
        let avatar_task = cx
            .background_executor()
            .spawn(async move { avatar_crop.map(|crop| crop.image_bytes()).transpose() });

        AppServices::run_future(
            cx,
            async move {
                let avatar_bytes = avatar_task.await?;
                service
                    .create_character(CreateCharacterDTO::new(
                        form.name,
                        form.code,
                        form.description,
                        avatar_bytes,
                    ))
                    .await
            },
            move |vm, result, cx| {
                vm.creating = false;
                cx.notify();

                match result {
                    Ok(()) => {
                        // 重新获取 character 列表
                        vm.list_character(cx);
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

    pub fn list_character(&mut self, cx: &mut Context<Self>) {
        if self.loading {
            return;
        }

        self.set_loading(cx, true);

        let service = self.character_service.clone();

        AppServices::run_future(cx, async move { service.list().await }, |vm, result, cx| {
            match result {
                Ok(characters) => {
                    // 优先保留当前选中的角色，否则默认选中第一个
                    vm.selected_character = vm
                        .current_character()
                        .and_then(|current| characters.iter().find(|c| c.id == current.id))
                        .or_else(|| characters.first())
                        .cloned();

                    vm.character_list = characters
                }
                Err(message) => {
                    let entity_id = cx.entity_id();
                    cx.with_window(entity_id, |window, cx| {
                        window.push_notification(Notification::error(message), cx);
                    });
                }
            }

            vm.set_loading(cx, false);
        })
    }
}

pub struct CreateCharacterForm {
    pub name: String,
    pub code: String,
    pub description: String,
    pub avatar_crop: Option<ImageCropperState>,
}
