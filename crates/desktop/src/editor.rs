//! Edit a part in place.
use super::*;
use kerfplot_core::{A350_50W, A350_200W, Axis, Entry, Origin, default_pitch};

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
        entry: if matches!(operation, Operation::Slot { .. }) {
            Entry::Ramp
        } else {
            Entry::Helix
        },
        plunge_capable: false,
    }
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
        let pitch = matches!(
            j.operation,
            Operation::Drill { .. } | Operation::Grid { .. } | Operation::M4 { .. }
        ) && j.entry != Entry::Plunge;
        number(
            ui,
            if pitch { "Pitch / turn" } else { "Step-down" },
            &mut j.step_down,
        );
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

fn kind(op: Operation) -> &'static str {
    match op {
        Operation::Face { .. } => "Facing",
        Operation::Wasteboard { .. } => "Wasteboard",
        Operation::Drill { .. } => "Bore",
        Operation::Grid { .. } => "Hole grid",
        Operation::Slot { .. } => "Slot",
        Operation::M4 { .. } => "M4 recess",
    }
}

impl Desktop {
    pub(super) fn edit_panel(&mut self, ui: &mut Ui) {
        let before = self.program.clone();
        let p = &mut self.program;
        ui.heading("Part setup");
        Grid::new("setup").show(ui, |ui| {
            number(ui, "Cutter Ø (mm)", &mut p.tool_diameter);
            number(ui, "Clearance (mm)", &mut p.clearance);
        });
        if before.tool_diameter != p.tool_diameter {
            for c in &mut p.operations {
                c.plunge_capable = false;
            }
        }
        ui.separator();
        let ops = &mut p.operations;
        ui.horizontal(|ui| {
            ui.heading("Operations");
            ui.menu_button("+ Add operation", |ui| {
                for (name, op) in TEMPLATES {
                    if ui.button(name).clicked() {
                        self.selected = ops.len();
                        ops.push(template(op).into());
                        ui.close();
                    }
                }
            });
        });
        for (i, c) in ops.iter().enumerate() {
            ui.selectable_value(
                &mut self.selected,
                i,
                format!("{}.  {}    ({}, {})", i + 1, kind(c.operation), c.x, c.y),
            );
        }
        if !ops.is_empty() {
            let i = self.selected;
            ui.horizontal(|ui| {
                if ui.add_enabled(i > 0, Button::new("Up")).clicked() {
                    ops.swap(i, i - 1);
                    self.selected -= 1;
                }
                if ui
                    .add_enabled(i + 1 < ops.len(), Button::new("Down"))
                    .clicked()
                {
                    ops.swap(i, i + 1);
                    self.selected += 1;
                }
                if ui.button("Duplicate").clicked() {
                    ops.insert(i + 1, ops[i]);
                    self.selected += 1;
                }
                if ui.button("Remove").clicked() {
                    ops.remove(i);
                    self.selected = i.min(ops.len().saturating_sub(1));
                }
            });
        }
        if let Some(c) = p.operations.get(self.selected).copied() {
            ui.separator();
            ui.heading(format!("{}. {}", self.selected + 1, kind(c.operation)));
            let mut j = p.job(c);
            let (mut x, mut y) = (c.x, c.y);
            ui.push_id(self.selected, |ui| {
                Grid::new("position").show(ui, |ui| {
                    number(ui, "X (mm)", &mut x);
                    number(ui, "Y (mm)", &mut y);
                });
                fields(ui, &mut j);
            });
            p.operations[self.selected] = Cut { x, y, ..j.into() };
        }
        if *p != before {
            self.refresh();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_template_round_trips_and_requires_explicit_plunge_consent() {
        for (_, op) in TEMPLATES {
            let program = Program::from(template(op));
            let text = serde_json::to_string(&program).unwrap();
            let mut reopened: Program = serde_json::from_str(&text).unwrap();
            assert_eq!(reopened, program);
            assert!(kerfplot_output::compile(&reopened).is_ok());
            reopened.operations[0].entry = Entry::Plunge;
            assert!(kerfplot_output::compile(&reopened).is_err());
            reopened.operations[0].plunge_capable = true;
            assert!(kerfplot_output::compile(&reopened).is_ok());
        }
    }
}
