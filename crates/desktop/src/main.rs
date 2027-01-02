//! Create and inspect portable Kerfplot jobs.
mod editor;
mod viewport;
use armature_egui::foundations;
use eframe::egui::{self, *};
use kerfplot_core::{Job, Motion, Operation, plan};
use std::path::Path;
use viewport::View;

const SAMPLE: &str = include_str!("../../../examples/grid.json");
const INK: Color32 = Color32::from_rgb(15, 29, 44);
const TEAL: Color32 = Color32::from_rgb(64, 222, 200);
const GOLD: Color32 = Color32::from_rgb(255, 186, 86);

struct Inspection {
    name: String,
    job: Job,
    moves: Vec<Motion>,
    bounds: Rect,
    index: usize,
    playing: bool,
    view: View,
}

impl Inspection {
    fn parse(name: String, text: &str) -> Result<Self, String> {
        Self::build(
            name,
            serde_json::from_str(text).map_err(|e| format!("Invalid job: {e}"))?,
        )
    }

    fn build(name: String, job: Job) -> Result<Self, String> {
        let plan = plan(job)?;
        let moves = kerfplot_output::checked(&plan)?;
        let mut bounds = Rect::NOTHING;
        for m in &moves {
            bounds.extend_with(viewport::point(m));
        }
        let bounds = bounds.expand(plan.job.tool_diameter as f32 / 2.);
        Ok(Self {
            name,
            job: plan.job,
            index: moves.len() - 1,
            moves,
            bounds,
            playing: false,
            view: View::default(),
        })
    }

    fn kind(&self) -> &'static str {
        match self.job.operation {
            Operation::Face { .. } => "Facing",
            Operation::Wasteboard { .. } => "Wasteboard",
            Operation::Drill { .. } => "Bore",
            Operation::Grid { .. } => "Hole grid",
            Operation::Slot { .. } => "Slot",
            Operation::M4 { .. } => "M4 recess",
        }
    }
    fn details(&self, ui: &mut Ui) {
        let j = self.job;
        let m = self.moves[self.index];
        let kind = self.kind();
        ui.spacing_mut().interact_size.y = 21.;
        ui.heading(kind);
        ui.label(&self.name);
        ui.add_space(14.);
        ui.strong("Job   /   mm");
        Grid::new("measurements").spacing([15., 9.]).show(ui, |ui| {
            for (label, value) in [
                (
                    "Origin",
                    match j.origin {
                        kerfplot_core::Origin::Center => "Centre",
                        _ => "Lower left",
                    }
                    .to_string(),
                ),
                ("Cutter", format!("Ø {:.3}", j.tool_diameter)),
                ("Entry", format!("{:?}", j.entry)),
                ("Depth", format!("{:.3}", j.depth)),
                ("Clearance", format!("{:.3}", j.clearance)),
                ("Sweep X", format!("{:.3}", self.bounds.width())),
                ("Sweep Y", format!("{:.3}", self.bounds.height())),
            ] {
                ui.label(label);
                ui.monospace(value);
                ui.end_row();
            }
        });
        ui.add_space(12.);
        ui.separator();
        ui.strong("Cutter position   /   mm");
        ui.monospace(format!("X {:>10.3}\nY {:>10.3}\nZ {:>10.3}", m.x, m.y, m.z));
        ui.label(
            m.feed
                .map_or("Rapid travel".to_owned(), |f| format!("{f} mm/min")),
        );
        ui.add_space(12.);
        ui.small("Stock, fixtures and machine limits are unknown.");
    }

    fn seek(&mut self, index: usize) {
        self.index = index.min(self.moves.len() - 1);
        self.playing = false;
    }

    fn controls(&mut self, ui: &mut Ui) {
        let last = self.moves.len() - 1;
        if !ui.ctx().egui_wants_keyboard_input() && ui.input(|i| i.key_pressed(Key::ArrowLeft)) {
            self.seek(self.index.saturating_sub(1));
        }
        if !ui.ctx().egui_wants_keyboard_input() && ui.input(|i| i.key_pressed(Key::ArrowRight)) {
            self.seek(self.index + 1);
        }
        ui.horizontal_wrapped(|ui| {
            if ui.button("Start").clicked() {
                self.seek(0);
            }
            if ui
                .button(if self.playing { "Pause" } else { "Play" })
                .clicked()
            {
                if self.index == last {
                    self.index = 0;
                }
                self.playing = !self.playing;
            }
            if ui.button("Previous").clicked() {
                self.seek(self.index.saturating_sub(1));
            }
            if ui.button("Next").clicked() {
                self.seek(self.index + 1);
            }
            if ui.button("End").clicked() {
                self.seek(last);
            }
            ui.monospace(format!("Move {} / {}", self.index + 1, last + 1));
            ui.weak("Z profile   /   Centre line = surface");
        });
        let (area, area_response) =
            ui.allocate_exact_size(vec2(ui.available_width() - 8., 44.), Sense::hover());
        area_response.on_hover_text("Top: clearance    Middle: Z zero    Bottom: target depth. Each half has its own scale.");
        let p = ui.painter();
        let job = self.job;
        let y = |z: f64| {
            area.center().y
                - (area.height() / 2. - 3.)
                    * (z / if z > 0. { job.clearance } else { job.depth }) as f32
        };
        let x = |i: usize| area.left() + area.width() * i as f32 / last as f32;
        p.rect_filled(area, 4., INK);
        p.hline(area.x_range(), y(0.), (1., Color32::GRAY));
        let points = self
            .moves
            .iter()
            .enumerate()
            .map(|(i, m)| pos2(x(i), y(m.z)))
            .collect();
        p.add(Shape::line(points, (1.5, TEAL)));
        p.vline(x(self.index), area.y_range(), (2., GOLD));
        ui.spacing_mut().slider_width = ui.available_width() - 8.;
        if ui
            .add(Slider::new(&mut self.index, 0..=last).show_value(false))
            .changed()
        {
            self.playing = false;
        }
    }
}

struct Desktop {
    editor: Option<editor::Editor>,
    current: Inspection,
    error: Option<String>,
}

impl Desktop {
    fn sample() -> Self {
        Self {
            editor: None,
            current: Inspection::parse("Example · grid.json".into(), SAMPLE)
                .expect("valid bundled example"),
            error: None,
        }
    }
    fn open(&mut self, path: &Path) {
        let name = path
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned();
        let text = std::fs::read_to_string(path).map_err(|e| e.to_string());
        self.replace(name, text);
    }
    fn replace(&mut self, name: String, text: Result<String, String>) {
        self.current.playing = false;
        match text.and_then(|s| Inspection::parse(name.clone(), &s)) {
            Ok(next) => {
                self.current = next;
                self.error = None;
            }
            Err(e) => {
                self.error = Some(format!(
                    "Cannot open {name}. {e}. Still showing {}.",
                    self.current.name
                ))
            }
        }
    }
    fn draw(&mut self, ui: &mut Ui) {
        if self.editor.is_none()
            && let Some(path) =
                ui.input(|i| i.raw.dropped_files.first().map(|f| f.path().to_owned()))
        {
            self.open(&path);
        }
        egui::Panel::top("header")
            .frame(Frame::new().inner_margin(14).fill(ui.visuals().panel_fill))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.heading("Kerfplot");
                    self.toolbar(ui);
                });
                if let Some(e) = &self.error {
                    ui.colored_label(ui.visuals().error_fg_color, e);
                }
            });
        if self.editor.is_some() {
            egui::Panel::left("editor")
                .exact_size(320.)
                .resizable(false)
                .show(ui, |ui| {
                    ScrollArea::vertical().show(ui, |ui| self.edit_panel(ui));
                });
            if let Some(reason) = self.problem() {
                CentralPanel::default().show(ui, |ui| {
                    ui.add_space(30.);
                    ui.heading("Check job settings");
                    ui.colored_label(ui.visuals().error_fg_color, reason);
                    ui.label("Preview and saving will resume when the job is valid.");
                });
                return;
            }
        }
        let c = &mut self.current;
        if c.playing {
            c.index = (c.index + 1).min(c.moves.len() - 1);
            c.playing = c.index < c.moves.len() - 1;
            ui.ctx().request_repaint();
        }
        egui::Panel::bottom("transport")
            .resizable(false)
            .show(ui, |ui| {
                ui.add_space(8.);
                if self.editor.is_some() {
                    let m = c.moves[c.index];
                    ui.monospace(format!(
                        "X {:.3}   Y {:.3}   Z {:.3}   /   Sweep {:.3} × {:.3} mm",
                        m.x,
                        m.y,
                        m.z,
                        c.bounds.width(),
                        c.bounds.height()
                    ));
                }
                c.controls(ui);
                ui.add_space(8.);
            });
        if self.editor.is_none() {
            egui::Panel::left("job")
                .exact_size(245.)
                .resizable(false)
                .show(ui, |ui| {
                    ScrollArea::vertical().show(ui, |ui| {
                        ui.add_space(12.);
                        c.details(ui);
                    });
                });
        }
        CentralPanel::no_frame()
            .frame(Frame::new().fill(INK))
            .show(ui, |ui| viewport::draw(ui, c));
    }
}
impl eframe::App for Desktop {
    fn ui(&mut self, ui: &mut Ui, _: &mut eframe::Frame) {
        self.draw(ui);
    }
}

fn main() -> eframe::Result {
    let mut app = Desktop::sample();
    if let Some(arg) = std::env::args_os().nth(1) {
        app.open(Path::new(&arg));
    }
    let options = eframe::NativeOptions {
        viewport: ViewportBuilder::default()
            .with_inner_size([1120., 760.])
            .with_min_inner_size([840., 600.]),
        ..Default::default()
    };
    eframe::run_native(
        "Kerfplot",
        options,
        Box::new(|cc| {
            foundations::install(&cc.egui_ctx, foundations::Theme::default());
            Ok(Box::new(app))
        }),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn failed_open_preserves_the_previous_job_until_recovery() {
        let mut app = Desktop::sample();
        for bad in [
            Err("File unavailable".into()),
            Ok("{}".into()),
            Ok(SAMPLE.replace("5.0,", "1.0,")),
        ] {
            app.replace("bad.json".into(), bad);
            assert!(app.error.as_ref().unwrap().contains("bad.json"));
            assert!(app.current.name.contains("grid.json"));
        }
        app.replace(
            "face.json".into(),
            Ok(include_str!("../../../examples/face.json").into()),
        );
        assert!(app.error.is_none());
        assert_eq!(app.current.name, "face.json");
        assert!((app.current.bounds.width() - 63.175).abs() < 0.001);
        assert_eq!(app.current.moves.last().unwrap().z, 5.);
    }

    #[test]
    fn replay_visits_cut_depth_then_stops_at_clearance() {
        let ctx = Context::default();
        foundations::install(&ctx, foundations::Theme::default());
        let mut app = Desktop::sample();
        let bottom = app.current.moves.iter().position(|m| m.z == -1.).unwrap();
        app.current.seek(bottom);
        let render = |app: &mut Desktop| {
            let input = RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1120., 760.))),
                time: Some(0.),
                ..Default::default()
            };
            let mut frame = ctx.run_ui(input, |ui| app.draw(ui));
            frame.textures_delta.clear();
            frame
        };
        let frame = render(&mut app);
        let label_position = |label: &str| {
            frame
                .shapes
                .iter()
                .find_map(|shape| match &shape.shape {
                    Shape::Text(t) if t.galley.text() == label => Some((t.pos, shape.clip_rect)),
                    _ => None,
                })
                .unwrap_or_else(|| panic!("Missing {label}"))
        };
        let (toolbar, _) = label_position("Edit job");
        let (legend, canvas) = label_position("CUT");
        for label in ["3D", "Top", "Fit view", "Reset", "Isolate current cut"] {
            let (pos, _) = label_position(label);
            assert!(
                canvas.x_range().contains(pos.x) && pos.y > toolbar.y && pos.y < legend.y,
                "{label} outside viewport header {pos:?} {toolbar:?} {legend:?} {canvas:?}"
            );
        }
        assert!(
            frame
                .shapes
                .iter()
                .any(|s| matches!(&s.shape,Shape::Circle(circle) if circle.stroke.color==GOLD))
        );
        assert_eq!(app.current.moves[app.current.index].z, -1.);
        app.current.seek(app.current.moves.len() - 2);
        app.current.playing = true;
        let _ = render(&mut app);
        assert!(!app.current.playing);
        assert_eq!(app.current.moves[app.current.index].z, 5.);
    }
}
