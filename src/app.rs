use std::path::{Path, PathBuf};

use crate::ui;
use eframe::egui;

pub const APP_NAME: &str = "Bloco de Notas";
pub const UNTITLED_TITLE: &str = "Sem título - Bloco de Notas";

pub struct Notepad {
    pub text: String,
    pub file_path: Option<PathBuf>,
    pub title: String,
    title_dirty: bool,
}

impl Notepad {
    pub fn set_untitled_title(&mut self) {
        if self.title != UNTITLED_TITLE {
            self.title.clear();
            self.title.push_str(UNTITLED_TITLE);
            self.title_dirty = true;
        }
    }

    pub fn set_title_from_path(&mut self, path: &Path) {
        let file_name = path.file_name().unwrap_or_default().to_string_lossy();
        self.set_title(format!("{file_name} - {APP_NAME}"));
    }

    fn set_title(&mut self, next_title: String) {
        if self.title != next_title {
            self.title = next_title;
            self.title_dirty = true;
        }
    }
}

impl Default for Notepad {
    fn default() -> Self {
        Self {
            text: String::new(),
            file_path: None,
            title: UNTITLED_TITLE.to_string(),
            title_dirty: false,
        }
    }
}

impl eframe::App for Notepad {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        ui::menu::show(ctx, self);
        ui::editor::show(ctx, self);

        if self.title_dirty {
            ctx.send_viewport_cmd(egui::ViewportCommand::Title(self.title.clone()));
            self.title_dirty = false;
        }
    }
}
