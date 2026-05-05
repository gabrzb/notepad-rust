use eframe::egui;
use crate::ui;

pub struct Notepad {
    pub text: String,
    pub file_path: Option<String>,
    pub title: String,
}

impl Default for Notepad {
    fn default() -> Self {
        Self {
            text: String::new(),
            file_path: None,
            title: "Sem título - Bloco de Notas".to_string(),
        }
    }
}

impl eframe::App for Notepad {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        ui::menu::show(ctx, self);
        ui::editor::show(ctx, self);

        ctx.send_viewport_cmd(egui::ViewportCommand::Title(self.title.clone()));
    }
}