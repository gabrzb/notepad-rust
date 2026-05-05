use crate::app::Notepad;

pub fn new_file(app: &mut Notepad) {
    app.text.clear();
    app.file_path = None;
    app.title = "Sem título - Bloco de Notas".to_string();
}

pub fn open_file(app: &mut Notepad) {
    if let Some(path) = rfd::FileDialog::new()
        .add_filter("Texto", &["txt"])
        .pick_file()
    {
        if let Ok(content) = std::fs::read_to_string(&path) {
            app.text = content;
            app.title = format!(
                "{} - Bloco de Notas",
                path.file_name().unwrap_or_default().to_string_lossy()
            );
            app.file_path = Some(path.to_string_lossy().to_string());
        }
    }
}

pub fn save_file(app: &mut Notepad) {
    if let Some(ref path) = app.file_path.clone() {
        let _ = std::fs::write(path, &app.text);
    } else {
        save_as(app);
    }
}

pub fn save_as(app: &mut Notepad) {
    if let Some(path) = rfd::FileDialog::new()
        .add_filter("Texto", &["txt"])
        .save_file()
    {
        let _ = std::fs::write(&path, &app.text);
        app.title = format!(
            "{} - Bloco de Notas",
            path.file_name().unwrap_or_default().to_string_lossy()
        );
        app.file_path = Some(path.to_string_lossy().to_string());
    }
}