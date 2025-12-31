use eframe::egui;
use std::fs;
use std::path::Path;

/// スクリーンショットの保存を管理する構造体
pub struct Snapshot;

impl Snapshot {
    /// egui のスクリーンショット画像を PNG ファイルとして保存する
    pub fn save(image: &egui::ColorImage, path: impl AsRef<Path>) -> Result<(), String> {
        let parent = path
            .as_ref()
            .parent()
            .ok_or_else(|| "Invalid path: no parent directory".to_string())?;

        fs::create_dir_all(parent).map_err(|e| format!("Failed to create directory: {}", e))?;

        let pixels: Vec<u8> = image
            .pixels
            .iter()
            .flat_map(|c| [c.r(), c.g(), c.b(), c.a()])
            .collect();

        image::save_buffer(
            path,
            &pixels,
            image.width() as u32,
            image.height() as u32,
            image::ColorType::Rgba8,
        )
        .map_err(|e| format!("Screenshot error: {}", e))
    }
}
