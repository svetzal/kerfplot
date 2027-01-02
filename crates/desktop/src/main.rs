//! Create and inspect portable Kerfplot jobs.
mod document;
mod editor;
mod viewport;
use armature_egui::foundations;
use eframe::egui::{self, *};
use kerfplot_core::{Cut, Job, Motion, Operation, Program, plan};
use std::path::{Path, PathBuf};
use viewport::View;

#[cfg(test)]
const SAMPLE: &str = include_str!("../../../examples/grid.json");
const INK: Color32 = Color32::from_rgb(15, 29, 44);
const TEAL: Color32 = Color32::from_rgb(64, 222, 200);
const GOLD: Color32 = Color32::from_rgb(255, 186, 86);

struct Inspection {
    tool_diameter: f64,
    clearance: f64,
    depth: f64,
    moves: Vec<Motion>,
    operations: Vec<std::ops::Range<usize>>,
    bounds: Rect,
    index: usize,
    playing: bool,
    view: View,
}

impl Inspection {
    fn build(program: &Program) -> Result<Self, String> {
        let (moves, operations) = kerfplot_output::compile(program)?.into_parts();
        let mut bounds = Rect::NOTHING;
        for m in &moves {
            bounds.extend_with(viewport::point(m));
        }
        let bounds = bounds.expand(program.tool_diameter as f32 / 2.);
        Ok(Self {
            tool_diameter: program.tool_diameter,
            clearance: program.clearance,
            depth: program
                .operations
                .iter()
                .map(|c| c.depth)
                .fold(0., f64::max),
            index: moves.len() - 1,
            moves,
            operations,
            bounds,
            playing: false,
            view: View::default(),
        })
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

        let y = |z: f64| {
            area.center().y
                - (area.height() / 2. - 3.)
                    * (z / if z > 0. { self.clearance } else { self.depth }) as f32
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
    program: Program,
    selected: usize,
    source: Option<(PathBuf, String)>,
    dirty: bool,
    current: Option<Inspection>,
    error: Option<String>,
    invalid: Option<String>,
}
impl Desktop {
    fn new() -> Self {
        Self {
            program: Program {
                version: 1,
                tool_diameter: 3.175,
                clearance: 5.,
                operations: vec![],
            },
            selected: 0,
            source: None,
            dirty: false,
            current: None,
            error: None,
            invalid: None,
        }
    }
    #[cfg(test)]
    fn sample() -> Self {
        let mut app = Self::new();
        app.replace(Path::new("grid.json"), Ok(SAMPLE.into()));
        app
    }
    fn refresh(&mut self) {
        self.dirty = true;
        self.error = None;
        match Inspection::build(&self.program) {
            Ok(mut next) => {
                if let Some(old) = self.current.take() {
                    next.view = old.view;
                }
                self.current = Some(next);
                self.invalid = None;
            }
            Err(e) => {
                self.invalid = Some(e);
                self.current = None;
            }
        }
    }
    fn draw(&mut self, ui: &mut Ui) {
        if ui.input(|i| i.viewport().close_requested()) && !self.discard() {
            ui.ctx().send_viewport_cmd(ViewportCommand::CancelClose);
        }
        if let Some(path) = ui.input(|i| i.raw.dropped_files.first().map(|f| f.path().to_owned())) {
            self.open(&path);
        }
        egui::Panel::top("header")
            .frame(Frame::new().inner_margin(12).fill(ui.visuals().panel_fill))
            .show(ui, |ui| {
                ui.horizontal_wrapped(|ui| {
                    self.toolbar(ui);
                    ui.separator();
                    let name = self
                        .source
                        .as_ref()
                        .and_then(|(p, _)| p.file_name())
                        .and_then(|n| n.to_str())
                        .unwrap_or("Untitled");
                    let title = format!("{}{}", name, if self.dirty { " *" } else { "" });
                    ui.strong(&title);
                    ui.ctx()
                        .send_viewport_cmd(ViewportCommand::Title(format!("{title} | Kerfplot")));
                });
                if let Some(e) = &self.error {
                    ui.colored_label(ui.visuals().error_fg_color, e);
                }
            });
        egui::Panel::left("editor")
            .exact_size(320.)
            .resizable(false)
            .show(ui, |ui| {
                ScrollArea::vertical().show(ui, |ui| self.edit_panel(ui));
            });
        let Some(c) = &mut self.current else {
            CentralPanel::default().show(ui, |ui| {
                ui.vertical_centered(|ui| {
                    ui.add_space(80.);
                    if let Some(e) = &self.invalid {
                        ui.heading(e);
                    } else {
                        ui.heading("Add an operation or open a part to begin.");
                    }
                });
            });
            return;
        };
        if c.playing {
            c.index = (c.index + 1).min(c.moves.len() - 1);
            c.playing = c.index < c.moves.len() - 1;
            ui.ctx().request_repaint();
        }
        egui::Panel::bottom("transport")
            .resizable(false)
            .show(ui, |ui| {
                ui.add_space(8.);
                let m = c.moves[c.index];
                let feed = m.feed.map_or("Rapid".into(), |f| format!("{f} mm/min"));
                ui.monospace(format!(
                    "X {:.3}   Y {:.3}   Z {:.3}   {feed}   /   Sweep {:.3} × {:.3} mm",
                    m.x,
                    m.y,
                    m.z,
                    c.bounds.width(),
                    c.bounds.height()
                ));
                c.controls(ui);
                ui.add_space(8.);
            });
        CentralPanel::no_frame()
            .frame(Frame::new().fill(INK))
            .show(ui, |ui| viewport::draw(ui, c, self.selected));
    }
}
impl eframe::App for Desktop {
    fn ui(&mut self, ui: &mut Ui, _: &mut eframe::Frame) {
        self.draw(ui);
    }
}

fn main() -> eframe::Result {
    let mut app = Desktop::new();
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
            app.replace(Path::new("bad.json"), bad);
            assert!(app.error.as_ref().unwrap().contains("bad.json"));
            assert!(matches!(
                app.program.operations[0].operation,
                Operation::Grid { .. }
            ));
        }
        app.replace(
            Path::new("face.json"),
            Ok(include_str!("../../../examples/face.json").into()),
        );
        assert!(app.error.is_none());
        assert!(app.dirty && app.source.is_none());
        assert!((app.current.as_ref().unwrap().bounds.width() - 63.175).abs() < 0.001);
        assert_eq!(app.current.as_ref().unwrap().moves.last().unwrap().z, 5.);
    }

    #[test]
    fn replay_visits_cut_depth_then_stops_at_clearance() {
        let ctx = Context::default();
        foundations::install(&ctx, foundations::Theme::default());
        let mut app = Desktop::sample();
        let bottom = app
            .current
            .as_ref()
            .unwrap()
            .moves
            .iter()
            .position(|m| m.z == -1.)
            .unwrap();
        app.current.as_mut().unwrap().seek(bottom);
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
        let (toolbar, _) = label_position("Save");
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
        assert_eq!(
            app.current.as_ref().unwrap().moves[app.current.as_ref().unwrap().index].z,
            -1.
        );
        let end = app.current.as_ref().unwrap().moves.len() - 2;
        app.current.as_mut().unwrap().seek(end);
        app.current.as_mut().unwrap().playing = true;
        let _ = render(&mut app);
        assert!(!app.current.as_mut().unwrap().playing);
        assert_eq!(
            app.current.as_ref().unwrap().moves[app.current.as_ref().unwrap().index].z,
            5.
        );
    }

    #[test]
    fn part_round_trip_preserves_order_placement_and_entry() {
        let mut app = Desktop::new();
        let file = Path::new("part.kerfplot");
        app.replace(
            file,
            Ok(include_str!("../../../examples/part.kerfplot").into()),
        );
        assert!(!app.dirty);
        let first = app.current.as_ref().unwrap().moves[0];
        assert!(first.x < -19.);
        app.program.operations.swap(0, 1);
        app.program.operations[0].y = 41.;
        app.refresh();
        assert!(app.dirty);
        let text = serde_json::to_string_pretty(&app.program).unwrap();
        assert!(!text.contains("moves"));
        let mut reopened = Desktop::new();
        reopened.replace(file, Ok(text));
        assert_eq!(reopened.program, app.program);
        let path = kerfplot_output::compile(&reopened.program).unwrap();
        let m = path.moves();
        assert!(m[0].x > 19. && m[0].y > 36.);
        assert_eq!(path.gcode().matches("M3 P100").count(), 1);
        assert!(path.svg().contains("3 operations"));
        let mut crossings = 0;
        for pair in m.windows(2) {
            let [a, b] = [pair[0], pair[1]];
            if b.feed.is_none() && (a.x, a.y) != (b.x, b.y) {
                assert_eq!((a.z, b.z, a.feed, b.feed), (5., 5., None, None));
                if (a.x < -19.) != (b.x < -19.) {
                    crossings += 1;
                }
            }
            if b.z < 0. && b.z < a.z {
                assert_ne!((a.x, a.y), (b.x, b.y));
            }
        }
        assert_eq!(crossings, 2);
        app.program.operations[1].depth = -1.;
        app.refresh();
        assert!(app.current.is_none());
        assert!(app.invalid.as_ref().unwrap().contains("Operation 2"));
        app.program.operations[1].depth = 2.;
        app.refresh();
        assert!(app.current.is_some());
        app.replace(
            file,
            Ok(serde_json::to_string(&Program {
                version: 2,
                ..app.program.clone()
            })
            .unwrap()),
        );
        assert!(app.error.unwrap().contains("version 2"));
        assert_eq!(app.program, reopened.program);
    }

    #[test]
    fn editing_the_operation_list_changes_the_preview() {
        let mut app = Desktop::sample();
        let ctx = Context::default();
        let render = |app: &mut Desktop, events| {
            let mut frame = ctx.run_ui(
                RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1120., 760.))),
                    time: Some(0.),
                    events,
                    ..Default::default()
                },
                |ui| app.draw(ui),
            );
            frame.textures_delta.clear();
            frame
        };
        let click = |app: &mut Desktop, label: &str| {
            let frame = render(app, vec![]);
            let pos = frame
                .shapes
                .iter()
                .find_map(|s| match &s.shape {
                    Shape::Text(t) if t.galley.text() == label => {
                        Some(t.pos + t.galley.size() / 2.)
                    }
                    _ => None,
                })
                .unwrap();
            render(app, vec![Event::PointerMoved(pos)]);
            for pressed in [true, false] {
                render(
                    app,
                    vec![Event::PointerButton {
                        pos,
                        button: PointerButton::Primary,
                        pressed,
                        modifiers: Modifiers::NONE,
                    }],
                );
            }
        };
        let n = app.current.as_ref().unwrap().moves.len();
        click(&mut app, "Duplicate");
        assert_eq!(app.current.as_ref().unwrap().moves.len(), 2 * n);
        app.program.operations[1].x = 40.;
        click(&mut app, "Up");
        assert_eq!(app.program.operations[0].x, 40.);
        click(&mut app, "Down");
        assert_eq!(app.program.operations[1].x, 40.);
        click(&mut app, "Remove");
        assert_eq!(app.current.as_ref().unwrap().moves.len(), n);
        click(&mut app, "Remove");
        assert!(app.current.is_none());
        click(&mut app, "+ Add operation");
        click(&mut app, "Slot");
        assert!(app.current.is_some());
        assert_eq!(app.program.operations[0].entry, kerfplot_core::Entry::Ramp);
    }
}
