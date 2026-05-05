mod app;
mod file_ops;
mod ui;

use app::{APP_NAME, Notepad, UNTITLED_TITLE};

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_inner_size([800.0, 600.0])
            .with_title(UNTITLED_TITLE),
        ..Default::default()
    };

    eframe::run_native(APP_NAME, options, Box::new(|_cc| Box::new(Notepad::default())))
}
