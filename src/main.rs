use eframe::egui;

struct Notepad {
    text: String,
    file_path: Option<String>,
    title: String,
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
        // Barra de menu
        egui::TopBottomPanel::top("menu_bar").show(ctx, |ui| {
            egui::menu::bar(ui, |ui| {
                ui.menu_button("Arquivo", |ui| {
                    if ui.button("Novo").clicked() {
                        self.text.clear();
                        self.file_path = None;
                        self.title = "Sem título - Bloco de Notas".to_string();
                        ui.close_menu();
                    }

                    if ui.button("Abrir...").clicked() {
                        if let Some(path) = rfd::FileDialog::new()
                            .add_filter("Texto", &["txt"])
                            .pick_file()
                        {
                            if let Ok(content) = std::fs::read_to_string(&path) {
                                self.text = content;
                                let name = path.file_name()
                                    .unwrap_or_default()
                                    .to_string_lossy()
                                    .to_string();
                                self.title = format!("{} - Bloco de Notas", name);
                                self.file_path = Some(path.to_string_lossy().to_string());
                            }
                        }
                        ui.close_menu();
                    }

                    if ui.button("Salvar").clicked() {
                        if let Some(ref path) = self.file_path.clone() {
                            let _ = std::fs::write(path, &self.text);
                        } else {
                            self.save_as();
                        }
                        ui.close_menu();
                    }

                    if ui.button("Salvar como...").clicked() {
                        self.save_as();
                        ui.close_menu();
                    }

                    ui.separator();

                    if ui.button("Sair").clicked() {
                        std::process::exit(0);
                    }
                });

                ui.menu_button("Editar", |ui| {
                    if ui.button("Selecionar tudo").clicked() {
                        // egui gerencia o estado do TextEdit internamente
                        ui.close_menu();
                    }
                });
            });
        });

        // Área de texto principal
        egui::CentralPanel::default().show(ctx, |ui| {
            let available = ui.available_size();
            egui::ScrollArea::vertical().show(ui, |ui| {
                ui.add_sized(
                    available,
                    egui::TextEdit::multiline(&mut self.text)
                        .font(egui::TextStyle::Monospace)
                        .desired_rows(40)
                        .lock_focus(true),
                );
            });
        });

        // Atualiza título da janela
        ctx.send_viewport_cmd(egui::ViewportCommand::Title(self.title.clone()));
    }
}

impl Notepad {
    fn save_as(&mut self) {
        if let Some(path) = rfd::FileDialog::new()
            .add_filter("Texto", &["txt"])
            .save_file()
        {
            let _ = std::fs::write(&path, &self.text);
            let name = path.file_name()
                .unwrap_or_default()
                .to_string_lossy()
                .to_string();
            self.title = format!("{} - Bloco de Notas", name);
            self.file_path = Some(path.to_string_lossy().to_string());
        }
    }
}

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