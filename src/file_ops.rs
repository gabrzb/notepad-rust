use crate::app::Notepad;

pub fn new_file(app: &mut Notepad) {
    app.text.clear();
    app.file_path = None;
    app.set_untitled_title();
}

pub fn open_file(app: &mut Notepad) {
    if let Some(path) = rfd::FileDialog::new()
        .add_filter("Texto", &["txt"])
        .pick_file()
    {
        match std::fs::read_to_string(&path) {
            Ok(content) => {
                app.text = content;
                app.set_title_from_path(&path);
                app.file_path = Some(path);
            }
            Err(error) => {
                eprintln!("Falha ao abrir arquivo '{}': {error}", path.display());
            }
        }
    }
}

pub fn save_file(app: &mut Notepad) {
    if let Some(path) = app.file_path.as_deref() {
        if let Err(error) = std::fs::write(path, &app.text) {
            eprintln!("Falha ao salvar arquivo '{}': {error}", path.display());
        }
    } else {
        save_as(app);
    }
}

pub fn save_as(app: &mut Notepad) {
    if let Some(path) = rfd::FileDialog::new()
        .add_filter("Texto", &["txt"])
        .save_file()
    {
        if let Err(error) = std::fs::write(&path, &app.text) {
            eprintln!("Falha ao salvar arquivo '{}': {error}", path.display());
            return;
        }

        app.set_title_from_path(&path);
        app.file_path = Some(path);
    }
}
