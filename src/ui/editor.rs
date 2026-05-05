use eframe::egui;
use crate::app::Notepad;

pub fn show(ctx: &egui::Context, app: &mut Notepad) {
    egui::CentralPanel::default().show(ctx, |ui| {
        let available = ui.available_size();
        egui::ScrollArea::vertical().show(ui, |ui| {
            ui.add_sized(
                available,
                egui::TextEdit::multiline(&mut app.text)
                    .font(egui::TextStyle::Monospace)
                    .desired_rows(40)
                    .lock_focus(true),
            );
        });
    });
}