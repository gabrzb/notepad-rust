mod app;
mod file_ops;
mod ui;

use app::Notepad;

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([800.0, 600.0])
            .with_title("Sem título - Bloco de Notas"),
        ..Default::default()
    };

    eframe::run_native(
        "Bloco de Notas",
        options,
        Box::new(|_cc| Box::new(Notepad::default())),
    )
}