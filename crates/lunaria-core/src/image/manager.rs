use crate::image::dto::ImageDTO;
use crate::project::ProjectService;
use anyhow::Result;
use lunaria_di::service;
use std::fs;
use std::io::Write;
use std::path::PathBuf;
use tempfile::NamedTempFile;

pub struct ImageInfo {
    pub relative_path: PathBuf,
    pub absolute_path: PathBuf,
}

#[service]
#[derive(Clone)]
pub struct ImageManager {
    project_service: ProjectService,
}

impl ImageManager {
    pub async fn save_image(&self, dto: ImageDTO, image_bytes: Vec<u8>) -> Result<ImageInfo> {
        // 获取项目地址
        let project = self.project_service.current_project().await?;

        let relative_path = dto.relative_path();
        let absolute_path = project.path().join(&relative_path);

        tokio::task::spawn_blocking(move || {
            // 保存文件夹
            let mut directory = absolute_path.clone();
            directory.pop();
            fs::create_dir_all(&directory)?;

            let mut file = NamedTempFile::new_in(directory)?;
            file.write_all(&image_bytes)?;
            file.persist(&absolute_path)
                .map_err(|e| e.error)?;

            Ok(ImageInfo {
                relative_path,
                absolute_path,
            })
        })
        .await?
    }
}
