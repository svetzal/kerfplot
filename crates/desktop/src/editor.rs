//! Draft changes remain separate from the original inspection until saved.
use super::*;
use kerfplot_core::{A350_50W, A350_200W, Axis, Entry, Origin, default_pitch};
use std::io::Write;

const TEMPLATES: [(&str, Operation); 6] = [
    (
        "Facing",
        Operation::Face {
            width: 60.,
            length: 30.,
            step_over: 2.,
            helix_pitch: default_pitch(),
        },
    ),
    (
        "Bore",
        Operation::Drill {
            diameter: 10.,
            step_over: None,
        },
    ),
    (
        "Hole grid",
        Operation::Grid {
            diameter: 5.,
            step_over: None,
            columns: 3,
            rows: 2,
            pitch_x: 15.,
            pitch_y: 15.,
        },
    ),
    (
        "M4 recess",
        Operation::M4 {
            diameter: 8.,
            countersink_depth: 1.,
            step_over: None,
        },
    ),
    (
        "Slot",
        Operation::Slot {
            length: 30.,
            axis: Axis::Horizontal,
        },
    ),
    (
        "Wasteboard",
        Operation::Wasteboard {
            width: 60.,
            length: 45.,
            step_over: 1.,
            helix_pitch: default_pitch(),
        },
    ),
];

fn template(operation: Operation) -> Job {
    let bore = matches!(
        operation,
        Operation::Drill { .. } | Operation::Grid { .. } | Operation::M4 { .. }
    );
    Job {
        operation,
        origin: Origin::Center,
        depth: if bore { 2. } else { 0.5 },
        tool_diameter: 3.175,
        step_down: if bore { default_pitch() } else { 1. },
        clearance: 5.,
        feed: A350_200W.0,
        entry_feed: A350_200W.1,
        plunge_feed: 30.,
        entry: Entry::Auto,
        plunge_capable: false,
    }
}

pub struct Editor {
    original: Inspection,
    draft: Job,
    invalid: Option<String>,
    new_job: bool,
}

fn number(ui: &mut Ui, label: &str, value: &mut f64) {
    ui.label(label);
    ui.add(DragValue::new(value).speed(0.05).max_decimals(6));
    ui.end_row();
}

fn radial_step(ui: &mut Ui, step: &mut Option<f64>, tool: f64) {
    let mut auto = step.is_none();
    ui.label("Half-tool step");
    if ui.checkbox(&mut auto, "Auto").changed() {
        *step = (!auto).then_some(tool / 2.);
    }
    ui.end_row();
    if let Some(value) = step {
        number(ui, "Step-over", value);
    } else {
        ui.label("Step-over");
        ui.monospace(format!("{:.4}", tool / 2.));
        ui.end_row();
    }
}

fn fields(ui: &mut Ui, j: &mut Job) {
    ui.spacing_mut().interact_size.y = 24.;
    ui.strong("Dimensions   /   mm");
    Grid::new("geometry").spacing([12., 5.]).show(ui, |ui| {
        if !matches!(j.operation, Operation::Drill { .. } | Operation::M4 { .. }) {
            ui.label("Origin");
            ui.horizontal(|ui| {
                ui.selectable_value(&mut j.origin, Origin::Center, "Centre");
                ui.selectable_value(&mut j.origin, Origin::LowerLeft, "Lower left");
            });
            ui.end_row();
        }
        match &mut j.operation {
            Operation::Face {
                width,
                length,
                step_over,
                helix_pitch,
            }
            | Operation::Wasteboard {
                width,
                length,
                step_over,
                helix_pitch,
            } => {
                number(ui, "Width", width);
                number(ui, "Length", length);
                number(ui, "Step-over", step_over);
                number(ui, "Helix pitch", helix_pitch);
            }
            Operation::Slot { length, axis } => {
                ui.label("Axis");
                ui.horizontal(|ui| {
                    ui.selectable_value(axis, Axis::Horizontal, "X");
                    ui.selectable_value(axis, Axis::Vertical, "Y");
                });
                ui.end_row();
                number(ui, "Length", length);
            }
            Operation::Drill {
                diameter,
                step_over,
            } => {
                number(ui, "Diameter", diameter);
                radial_step(ui, step_over, j.tool_diameter);
            }
            Operation::Grid {
                diameter,
                columns,
                rows,
                pitch_x,
                pitch_y,
                step_over,
            } => {
                number(ui, "Diameter", diameter);
                for (label, count) in [("Columns", columns), ("Rows", rows)] {
                    ui.label(label);
                    ui.add(DragValue::new(count));
                    ui.end_row();
                }
                number(ui, "Pitch X", pitch_x);
                number(ui, "Pitch Y", pitch_y);
                radial_step(ui, step_over, j.tool_diameter);
            }
            Operation::M4 {
                diameter,
                countersink_depth,
                step_over,
            } => {
                number(ui, "Head diameter", diameter);
                number(ui, "Recess depth", countersink_depth);
                radial_step(ui, step_over, j.tool_diameter);
            }
        }
        number(ui, "Depth", &mut j.depth);
        let previous = j.tool_diameter;
        number(ui, "Cutter Ø", &mut j.tool_diameter);
        if previous != j.tool_diameter {
            j.plunge_capable = false;
        }
        let pitch = matches!(
            j.operation,
            Operation::Drill { .. } | Operation::Grid { .. } | Operation::M4 { .. }
        ) && j.entry != Entry::Plunge;
        number(
            ui,
            if pitch { "Pitch / turn" } else { "Step-down" },
            &mut j.step_down,
        );
        number(ui, "Clearance", &mut j.clearance);
    });
    ui.separator();
    ui.horizontal(|ui| {
        ui.strong("Entry");
        let default = if matches!(j.operation, Operation::Slot { .. }) {
            Entry::Ramp
        } else {
            Entry::Helix
        };
        if ui
            .selectable_value(&mut j.entry, default, format!("{default:?}"))
            .changed()
        {
            j.plunge_capable = false;
        }
        if ui
            .selectable_value(&mut j.entry, Entry::Plunge, "Plunge")
            .changed()
        {
            j.plunge_capable = false;
        }
    });
    if j.entry == Entry::Plunge {
        ui.checkbox(&mut j.plunge_capable, "Cutter supports vertical plunging");
    }
    ui.separator();
    ui.strong("Feeds   /   mm/min");
    ui.horizontal(|ui| {
        ui.label("A350 presets");
        for (name, feeds) in [("50 W", A350_50W), ("200 W", A350_200W)] {
            if ui.button(name).clicked() {
                (j.feed, j.entry_feed) = feeds;
            }
        }
    });
    Grid::new("feeds").spacing([14., 5.]).show(ui, |ui| {
        number(ui, "Cutting", &mut j.feed);
        number(ui, "Entry", &mut j.entry_feed);
        number(ui, "Plunge", &mut j.plunge_feed);
    });
    ui.small("Experimental feeds. Check the tool, stock and machine limits independently.");
}

impl Desktop {
    fn begin(&mut self, new: Option<Operation>) {
        let (name, job) = match new {
            Some(op) => ("Untitled".to_owned(), template(op)),
            None => (self.current.name.clone(), self.current.job),
        };
        let preview = Inspection::build(name, job).expect("valid template or inspected job");
        self.current.playing = false;
        let draft = preview.job;
        self.editor = Some(Editor {
            original: std::mem::replace(&mut self.current, preview),
            draft,
            invalid: None,
            new_job: new.is_some(),
        });
        self.error = None;
    }

    fn revise(&mut self, draft: Job) {
        let editor = self.editor.as_mut().unwrap();
        editor.draft = draft;
        self.error = None;
        self.current.playing = false;
        match Inspection::build(self.current.name.clone(), draft) {
            Ok(mut next) => {
                editor.invalid = None;
                next.view = std::mem::take(&mut self.current.view);
                self.current = next;
            }
            Err(e) => editor.invalid = Some(e),
        }
    }

    fn cancel(&mut self) {
        self.current = self.editor.take().unwrap().original;
        self.error = None;
    }

    fn save(
        &mut self,
        name: String,
        write: impl FnOnce(&[u8]) -> std::io::Result<()>,
    ) -> Result<(), String> {
        if let Some(e) = &self.editor.as_ref().unwrap().invalid {
            return Err(e.clone());
        }
        let bytes = serde_json::to_vec_pretty(&self.current.job).map_err(|e| e.to_string())?;
        write(&bytes).map_err(|e| format!("Could not save {name}. {e}. Choose a new filename."))?;
        self.current.name = name;
        self.editor = None;
        self.error = None;
        Ok(())
    }

    fn save_file(&mut self, path: &Path) -> Result<(), String> {
        let name = path
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned();
        self.save(name, |bytes| {
            let mut file = std::fs::File::create_new(path)?;
            file.write_all(bytes)?;
            file.sync_all()
        })
    }

    fn discard_confirmed(&self) -> bool {
        self.editor
            .as_ref()
            .is_none_or(|e| !e.new_job && e.draft == e.original.job)
            || rfd::MessageDialog::new()
                .set_title("Discard unsaved changes?")
                .set_description("Your original file will stay unchanged.")
                .set_buttons(rfd::MessageButtons::YesNo)
                .show()
                == rfd::MessageDialogResult::Yes
    }

    pub fn toolbar(&mut self, ui: &mut Ui) {
        if ui.input(|i| i.viewport().close_requested()) && !self.discard_confirmed() {
            ui.ctx().send_viewport_cmd(ViewportCommand::CancelClose);
        }
        if let Some(e) = &self.editor {
            let valid = e.invalid.is_none();
            if ui.add_enabled(valid, Button::new("Save as…")).clicked()
                && let Some(mut path) = rfd::FileDialog::new()
                    .set_file_name("job.json")
                    .add_filter("Kerfplot job", &["json"])
                    .save_file()
            {
                if path.extension().is_none() {
                    path.set_extension("json");
                }
                if let Err(e) = self.save_file(&path) {
                    self.error = Some(e);
                }
            }
            if ui.button("Cancel").clicked() && self.editor.is_some() && self.discard_confirmed() {
                self.cancel();
            }
        } else {
            ui.menu_button("New job", |ui| {
                for (name, op) in TEMPLATES {
                    if ui.button(name).clicked() {
                        self.begin(Some(op));
                        ui.close();
                    }
                }
            });
            if ui.button("Open job…").clicked()
                && let Some(path) = rfd::FileDialog::new()
                    .add_filter("Kerfplot job", &["json"])
                    .pick_file()
            {
                self.open(&path);
            }
            if ui.button("Edit job").clicked() {
                self.begin(None);
            }
        }
    }

    pub fn edit_panel(&mut self, ui: &mut Ui) {
        let mut draft = self.editor.as_ref().unwrap().draft;
        ui.heading(self.current.kind());
        ui.label(format!("{}  ·  Draft", self.current.name));
        ui.small("Drag a value or click to type. Scroll for feeds.");
        ui.separator();
        fields(ui, &mut draft);
        if draft != self.editor.as_ref().unwrap().draft {
            self.revise(draft);
        }
    }
    pub fn problem(&self) -> Option<&str> {
        self.editor.as_ref()?.invalid.as_deref()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn render(app: &mut Desktop, ctx: &Context) -> Vec<String> {
        let mut frame = ctx.run_ui(
            RawInput {
                time: Some(0.),
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1200., 1100.))),
                ..Default::default()
            },
            |ui| app.draw(ui),
        );
        frame.textures_delta.clear();
        frame
            .shapes
            .into_iter()
            .filter_map(|s| match s.shape {
                Shape::Text(t) => Some(t.galley.text().to_owned()),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn each_template_previews_and_round_trips_through_the_shared_job_format() {
        for (name, op) in TEMPLATES {
            let mut app = Desktop::sample();
            app.begin(Some(op));
            let ctx = Context::default();
            render(&mut app, &ctx);
            let labels = render(&mut app, &ctx);
            assert!(labels.iter().any(|s| s == name), "{name}: {labels:?}");
            assert_eq!(app.current.job.operation, op);
            assert_eq!(
                app.current.job.entry,
                if name == "Slot" {
                    Entry::Ramp
                } else {
                    Entry::Helix
                }
            );
            let mut changed = app.current.job;
            changed.depth = 3.25;
            app.revise(changed);
            let mut bytes = vec![];
            app.save("copy.json".into(), |b| bytes.write_all(b))
                .unwrap();
            assert!(app.editor.is_none());
            let reopened =
                Inspection::parse("copy.json".into(), std::str::from_utf8(&bytes).unwrap())
                    .unwrap();
            assert_eq!(reopened.job, changed);
            assert!(reopened.moves.iter().any(|m| m.z == -3.25));
            assert_eq!(reopened.moves.len(), app.current.moves.len());
        }
    }

    #[test]
    fn rejected_changes_block_saving_and_recover_without_replacing_original() {
        let mut app = Desktop::sample();
        let original = app.current.job;
        app.begin(None);
        let mut job = original;
        job.tool_diameter = 6.;
        app.revise(job);
        let ctx = Context::default();
        render(&mut app, &ctx);
        assert!(
            render(&mut app, &ctx)
                .iter()
                .any(|s| s == "Check job settings")
        );
        assert!(
            app.save("stale.json".into(), |_| panic!("wrote stale plan"))
                .is_err()
        );
        job.tool_diameter = 3.;
        app.revise(job);
        assert!(app.problem().is_none());
        assert!(
            app.save("exists.json".into(), |_| Err(
                std::io::ErrorKind::AlreadyExists.into()
            ))
            .is_err()
        );
        assert_eq!(app.editor.as_ref().unwrap().draft, job);
        app.cancel();
        assert_eq!(app.current.job, original);
        assert!(app.editor.is_none());
    }

    #[test]
    fn vertical_entry_needs_confirmation_and_is_never_inherited_by_new_jobs() {
        let mut app = Desktop::sample();
        app.begin(None);
        let mut job = app.current.job;
        job.entry = Entry::Plunge;
        app.revise(job);
        assert!(app.problem().unwrap().contains("plunge-capable"));
        job.plunge_capable = true;
        app.revise(job);
        assert!(app.problem().is_none());
        app.save("explicit.json".into(), |_| Ok(())).unwrap();
        app.begin(Some(Operation::Drill {
            diameter: 5.,
            step_over: None,
        }));
        assert_eq!(app.current.job.entry, Entry::Helix);
        assert!(!app.current.job.plunge_capable);
    }
}
