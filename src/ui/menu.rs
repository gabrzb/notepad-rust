use eframe::egui;
use crate::app::Notepad;
use crate::file_ops;

pub fn show(ctx: &egui::Context, app: &mut Notepad) {
    egui::TopBottomPanel::top("menu_bar").show(ctx, |ui| {
        egui::menu::bar(ui, |ui| {
            arquivo_menu(ctx, ui, app);
            editar_menu(ui);
        });
    });
}

fn arquivo_menu(ctx: &egui::Context, ui: &mut egui::Ui, app: &mut Notepad) {
    ui.menu_button("Arquivo", |ui| {
        if ui.button("Novo").clicked() {
            file_ops::new_file(app);
            ui.close_menu();
        }
        if ui.button("Abrir...").clicked() {
            file_ops::open_file(app);
            ui.close_menu();
        }
        if ui.button("Salvar").clicked() {
            file_ops::save_file(app);
            ui.close_menu();
        }
        if ui.button("Salvar como...").clicked() {
            file_ops::save_as(app);
            ui.close_menu();
        }
        ui.separator();
        if ui.button("Sair").clicked() {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            ui.close_menu();
        }
    });
}

fn editar_menu(ui: &mut egui::Ui) {
    ui.menu_button("Editar", |ui| {
        // Futuramente: Ctrl+Z, buscar, etc.
        ui.label("Em breve...");
    });
}
