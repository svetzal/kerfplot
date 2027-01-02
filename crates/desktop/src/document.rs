//! Native document commands and file ownership.
use super::*;
use rfd::{FileDialog, MessageButtons, MessageDialog, MessageDialogResult};
use std::{fs, io::Write};

fn write(path: &Path, text: &str, previous: Option<&str>) -> std::io::Result<()> {
    if previous.is_none() {
        let mut file = fs::File::create_new(path)?;
        let result = file
            .write_all(text.as_bytes())
            .and_then(|()| file.sync_all());
        if result.is_err() {
            let _ = fs::remove_file(path);
        }
        return result;
    }
    let temp = path.with_file_name(format!(
        ".{}.{}.tmp",
        path.file_name().unwrap_or_default().to_string_lossy(),
        std::process::id()
    ));
    let mut file = fs::File::create_new(&temp)?;
    let result = (|| {
        file.write_all(text.as_bytes())?;
        file.sync_all()?;
        if Some(fs::read_to_string(path)?.as_str()) != previous {
            return Err(std::io::Error::other("File changed on disk. Use Save As."));
        }
        fs::rename(&temp, path)
    })();
    let _ = fs::remove_file(temp);
    result
}

impl Desktop {
    pub(super) fn discard(&self) -> bool {
        !self.dirty
            || MessageDialog::new()
                .set_title("Unsaved changes")
                .set_description("Discard changes to this part? Cancel to return and save.")
                .set_buttons(MessageButtons::OkCancelCustom(
                    "Discard".into(),
                    "Cancel".into(),
                ))
                .show()
                == MessageDialogResult::Custom("Discard".into())
    }

    pub(super) fn open(&mut self, path: &Path) {
        if !self.discard() {
            return;
        }
        self.replace(path, fs::read_to_string(path).map_err(|e| e.to_string()));
    }

    pub(super) fn replace(&mut self, path: &Path, text: Result<String, String>) {
        let load = |text: String| {
            let (program, source) = match serde_json::from_str::<Program>(&text) {
                Ok(p) => (p, Some((path.to_owned(), text))),
                Err(e) => {
                    let job = serde_json::from_str::<Job>(&text)
                        .map_err(|_| format!("Invalid document: {e}"))?;
                    (Program::from(plan(job)?.job), None)
                }
            };
            let current = Some(Inspection::build(&program)?);
            Ok::<_, String>(Self {
                program,
                current,
                dirty: source.is_none(),
                source,
                ..Self::new()
            })
        };
        match text.and_then(load) {
            Ok(next) => *self = next,
            Err(e) => self.error = Some(format!("Cannot open {}. {e}", path.display())),
        }
    }

    fn save(&mut self, copy: bool) -> Result<(), String> {
        if self.current.is_none() {
            return Err("Check the operations before saving.".into());
        }
        let text = serde_json::to_string_pretty(&self.program).map_err(|e| e.to_string())?;
        let path = if let Some((path, _)) = &self.source
            && !copy
        {
            path.clone()
        } else {
            let Some(mut path) = FileDialog::new()
                .add_filter("Kerfplot", &["kerfplot"])
                .set_file_name("Part.kerfplot")
                .save_file()
            else {
                return Ok(());
            };
            if path.extension().is_none() {
                path.set_extension("kerfplot");
            }
            path
        };
        let previous = self
            .source
            .as_ref()
            .filter(|(p, _)| *p == path)
            .map(|(_, s)| s.as_str());
        write(&path, &text, previous)
            .map_err(|e| format!("Cannot save {}. {e}", path.display()))?;
        self.source = Some((path, text));
        self.dirty = false;
        Ok(())
    }

    fn export(&self) -> Result<(), String> {
        let path = kerfplot_output::compile(&self.program)?;
        let Some(dest) = FileDialog::new()
            .add_filter("Snapmaker G-code", &["cnc"])
            .set_file_name("Part.cnc")
            .save_file()
        else {
            return Ok(());
        };
        write(&dest, &path.gcode(), None)
            .map_err(|e| format!("Cannot export {}. {e}", dest.display()))
    }

    pub(super) fn toolbar(&mut self, ui: &mut Ui) {
        let ctx = ui.ctx().clone();
        let shortcut = |key| ctx.input_mut(|i| i.consume_key(Modifiers::COMMAND, key));
        let copy = ui.input_mut(|i| i.consume_key(Modifiers::COMMAND | Modifiers::SHIFT, Key::S));
        if (ui.button("New").clicked() || shortcut(Key::N)) && self.discard() {
            *self = Self::new();
        }
        if (ui.button("Open…").clicked() || shortcut(Key::O))
            && let Some(path) = FileDialog::new()
                .add_filter("Kerfplot or job", &["kerfplot", "json"])
                .pick_file()
        {
            self.open(&path);
        }
        let valid = self.current.is_some();
        let save = ui.add_enabled(valid, Button::new("Save")).clicked() || shortcut(Key::S);
        if ui.add_enabled(valid, Button::new("Save As…")).clicked() || copy {
            self.error = self.save(true).err();
        } else if save {
            self.error = self.save(false).err();
        }
        if ui
            .add_enabled(valid, Button::new("Export G-code…"))
            .clicked()
        {
            self.error = self.export().err();
        }
    }
}
