//! Machine-independent job and motion model. Dimensions in millimetres.
use serde::{Deserialize, Serialize};
mod program;
pub use program::{Cut, Program};

/// Historical cutting and entry feeds in mm/min. These are unqualified presets.
pub const A350_50W: (f64, f64) = (400., 100.);
pub const A350_200W: (f64, f64) = (600., 300.);

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Origin {
    Center,
    LowerLeft,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Axis {
    Horizontal,
    Vertical,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum Operation {
    Face {
        width: f64,
        length: f64,
        step_over: f64,
        #[serde(default = "default_pitch")]
        helix_pitch: f64,
    },
    Drill {
        diameter: f64,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        step_over: Option<f64>,
    },
    M4 {
        diameter: f64,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        step_over: Option<f64>,
        countersink_depth: f64,
    },
    Slot {
        length: f64,
        axis: Axis,
    },
    Grid {
        diameter: f64,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        step_over: Option<f64>,
        columns: u32,
        rows: u32,
        pitch_x: f64,
        pitch_y: f64,
    },
    Wasteboard {
        width: f64,
        length: f64,
        step_over: f64,
        #[serde(default = "default_pitch")]
        helix_pitch: f64,
    },
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Entry {
    #[default]
    Auto,
    Helix,
    Ramp,
    Plunge,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Job {
    pub operation: Operation,
    pub origin: Origin,
    pub depth: f64,
    pub tool_diameter: f64,
    pub step_down: f64,
    pub clearance: f64,
    pub feed: f64,
    pub entry_feed: f64,
    pub plunge_feed: f64,
    #[serde(default)]
    pub entry: Entry,
    #[serde(default)]
    pub plunge_capable: bool,
}

#[derive(Debug, Clone, Copy, Serialize)]
pub struct Motion {
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub feed: Option<f64>,
}

#[derive(Debug, Serialize)]
pub struct Plan {
    pub job: Job,
    pub moves: Vec<Motion>,
}

pub const MAX_MOVES: usize = 200_000;
const M4_SHAFT: f64 = 4.75;
const SEGMENTS: u32 = 64;

pub const fn default_pitch() -> f64 {
    0.3
}

fn dimension(name: &str, value: f64) -> Result<(), String> {
    if !(0.001..=1_000_000.).contains(&value) {
        return Err(format!(
            "{name} must be finite and between 0.001 and 1000000"
        ));
    }
    Ok(())
}

/// Resolve a single operation into absolute tool-centre moves in work coordinates.
/// Z zero is the stock surface. The first and last positions are at clearance.
/// A rapid move has no feed. All feeds are in millimetres per minute.
///
/// This checks operation geometry, not machine travel, tooling or fixtures.
///
/// ```
/// use kerfplot_core::{plan, Job, Operation, Origin};
/// let plan = plan(Job {
///     operation: Operation::Drill { diameter: 5.0, step_over:None }, origin: Origin::Center,
///     depth: 2.0, tool_diameter: 3.175, step_down: 0.3, clearance: 5.0,
///     entry: Default::default(), plunge_capable: false,
///     feed: 400.0, entry_feed: 100.0, plunge_feed: 30.0,
/// })?;
/// assert_eq!(plan.moves.last().unwrap().z, 5.0);
/// # Ok::<(), String>(())
/// ```
pub fn plan(mut job: Job) -> Result<Plan, String> {
    for (name, value) in [
        ("depth", job.depth),
        ("tool diameter", job.tool_diameter),
        ("step down", job.step_down),
        ("clearance", job.clearance),
        ("feed", job.feed),
        ("entry feed", job.entry_feed),
        ("plunge feed", job.plunge_feed),
    ] {
        dimension(name, value)?;
    }
    let default_entry = match job.operation {
        Operation::Slot { .. } => Entry::Ramp,
        _ => Entry::Helix,
    };
    match job.entry {
        Entry::Auto => job.entry = default_entry,
        Entry::Plunge if !job.plunge_capable => {
            return Err("plunge entry requires a plunge-capable cutter (--plunge-capable)".into());
        }
        Entry::Plunge => (),
        entry if entry != default_entry => {
            return Err(
                "ramp entry requires a slot and a tool-width slot cannot fit a helix".into(),
            );
        }
        _ => (),
    }
    let mut path = Plan {
        job,
        moves: Vec::new(),
    };
    match job.operation {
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
            dimension("helix pitch", helix_pitch)?;
            dimension("width", width)?;
            dimension("length", length)?;
            dimension("step over", step_over)?;
            if step_over >= job.tool_diameter {
                return Err("step over must be smaller than tool diameter".into());
            }
            let left = job.origin.start(width);
            let right = left + width;
            let bottom = job.origin.start(length);
            // Inset cnc-gen's 1.2-diameter entry to keep the tool centre inside the job.
            let r = job.tool_diameter * 0.1;
            let (x, y) = if job.entry == Entry::Helix {
                if width.min(length) < 2. * r {
                    return Err("facing rectangle cannot fit the entry helix".into());
                }
                (right - 2. * r, bottom + r)
            } else {
                (right, bottom)
            };
            path.rapid(x, y)?;
            path.cut(x, y, 0., job.plunge_feed)?;
            let mut previous = 0.;
            for depth in passes(job.depth, job.step_down) {
                if previous > 0. {
                    path.cut(x, y, -previous, job.feed)?;
                }
                if job.entry == Entry::Helix {
                    path.helix(right - r, y, r, previous, depth, helix_pitch)?;
                    path.cut(right, bottom, -depth, job.entry_feed)?;
                } else {
                    path.cut(right, bottom, -depth, job.plunge_feed)?;
                }
                path.cut(left, bottom, -depth, job.entry_feed)?;
                let mut last = bottom;
                for offset in passes(length, step_over) {
                    // Retrace the cleared row before stepping over at cutting depth.
                    path.cut(right, last, -depth, job.feed)?;
                    last = bottom + offset;
                    path.cut(right, last, -depth, job.entry_feed)?;
                    path.cut(left, last, -depth, job.feed)?;
                }
                previous = depth;
            }
            path.rapid(left, bottom + length)?;
        }
        Operation::Slot { length, axis } => {
            dimension("slot length", length)?;
            let start = job.origin.start(length);
            let point = |pos| match axis {
                Axis::Horizontal => (pos, 0.),
                Axis::Vertical => (0., pos),
            };
            let mut here = point(start);
            let mut there = point(start + length);
            path.rapid(here.0, here.1)?;
            path.cut(here.0, here.1, 0., job.plunge_feed)?;
            let mut previous = 0.;
            for depth in passes(job.depth, job.step_down) {
                if job.entry == Entry::Ramp {
                    // Limit the drop to 1 mm per 20 mm of centre travel.
                    for drop in passes(depth - previous, length / 20.) {
                        std::mem::swap(&mut here, &mut there);
                        path.cut(
                            here.0,
                            here.1,
                            -(previous + drop).min(depth),
                            job.entry_feed,
                        )?;
                    }
                } else {
                    path.cut(here.0, here.1, -depth, job.plunge_feed)?;
                }
                std::mem::swap(&mut here, &mut there);
                path.cut(here.0, here.1, -depth, job.feed)?;
                previous = depth;
            }
            path.rapid(here.0, here.1)?;
        }
        Operation::Drill {
            diameter,
            step_over,
        } => {
            job.check_hole(diameter)?;
            path.bore((0., 0.), diameter, job.depth, step_over, None)?;
        }
        Operation::M4 {
            diameter,
            step_over,
            countersink_depth,
        } => {
            job.check_hole(M4_SHAFT)?;
            dimension("head diameter", diameter)?;
            dimension("countersink depth", countersink_depth)?;
            if countersink_depth >= job.depth {
                return Err("countersink depth must be less than total depth".into());
            }
            if diameter <= M4_SHAFT {
                return Err("head diameter must exceed 4.75 mm".into());
            }
            path.bore((0., 0.), M4_SHAFT, job.depth, step_over, None)?;
            path.bore(
                (0., 0.),
                diameter,
                countersink_depth,
                step_over,
                Some(M4_SHAFT),
            )?;
        }
        Operation::Grid {
            diameter,
            step_over,
            columns,
            rows,
            pitch_x,
            pitch_y,
        } => {
            job.check_hole(diameter)?;
            dimension("pitch x", pitch_x)?;
            dimension("pitch y", pitch_y)?;
            if columns == 0 || rows == 0 {
                return Err("grid must have at least one column and one row".into());
            }
            if (columns > 1 && pitch_x < diameter) || (rows > 1 && pitch_y < diameter) {
                return Err("grid pitch must prevent overlapping holes".into());
            }
            let width = f64::from(columns - 1) * pitch_x;
            let length = f64::from(rows - 1) * pitch_y;
            let radius = (diameter - job.tool_diameter) / 2.;
            if width.max(length) + radius > 1_000_000. {
                return Err("grid span plus tool-centre offset exceeds 1000000 mm".into());
            }
            for column in 0..columns {
                for row in 0..rows {
                    path.bore(
                        (
                            job.origin.start(width) + f64::from(column) * pitch_x,
                            job.origin.start(length) + f64::from(row) * pitch_y,
                        ),
                        diameter,
                        job.depth,
                        step_over,
                        None,
                    )?;
                }
            }
        }
    }
    Ok(path)
}

impl Origin {
    fn start(self, extent: f64) -> f64 {
        match self {
            Self::Center => -extent / 2.,
            Self::LowerLeft => 0.,
        }
    }
}

impl Job {
    fn check_hole(self, diameter: f64) -> Result<(), String> {
        if !matches!(self.operation, Operation::Grid { .. })
            && !matches!(self.origin, Origin::Center)
        {
            return Err("single holes require center origin".into());
        }
        dimension("hole diameter", diameter)?;
        if diameter < self.tool_diameter {
            return Err("hole diameter cannot be smaller than the cutter".into());
        }
        Ok(())
    }
}

// Integer indices avoid accumulated drift. The last pass always hits the exact target.
fn passes(extent: f64, increment: f64) -> impl Iterator<Item = f64> {
    // For example, 0.28 / 0.04 rounds slightly above seven in binary.
    let ratio = extent / increment;
    let count = if (ratio.round() - ratio).abs() <= 2. * f64::EPSILON * ratio {
        ratio.round()
    } else {
        ratio.ceil()
    } as u32;
    (1..=count).map(move |i| {
        if i == count {
            extent
        } else {
            (f64::from(i) * increment).min(extent)
        }
    })
}

impl Plan {
    fn push(&mut self, motion: Motion) -> Result<(), String> {
        if self.moves.len() >= MAX_MOVES {
            return Err(format!("plan exceeds {MAX_MOVES} moves"));
        }
        self.moves.push(motion);
        Ok(())
    }

    fn rapid(&mut self, x: f64, y: f64) -> Result<(), String> {
        self.push(Motion {
            x,
            y,
            z: self.job.clearance,
            feed: None,
        })
    }

    fn cut(&mut self, x: f64, y: f64, z: f64, feed: f64) -> Result<(), String> {
        self.push(Motion {
            x,
            y,
            z,
            feed: Some(feed),
        })
    }

    fn bore(
        &mut self,
        centre: (f64, f64),
        diameter: f64,
        depth: f64,
        step_over: Option<f64>,
        cleared_diameter: Option<f64>,
    ) -> Result<(), String> {
        let tool = self.job.tool_diameter;
        let step = step_over.unwrap_or(tool / 2.);
        if step_over.is_some() {
            dimension("bore step over", step)?;
        }
        if step >= tool {
            return Err("bore step over must be smaller than tool diameter".into());
        }
        let wall = (diameter - tool) / 2.;
        // The first orbit must sweep the centre. A recess starts at the cleared shaft.
        let start = if let Some(shaft) = cleared_diameter {
            (shaft - tool) / 2.
        } else {
            let first = wall.min(tool / 2.);
            self.ring(centre, first, depth)?;
            first
        };
        let distance = wall - start;
        for offset in passes(distance, step) {
            let radius = if offset == distance {
                wall
            } else {
                start + offset
            };
            self.ring(centre, radius, depth)?;
        }
        Ok(())
    }

    fn ring(&mut self, (x, y): (f64, f64), radius: f64, depth: f64) -> Result<(), String> {
        let job = self.job;
        self.rapid(x - radius, y)?;
        self.cut(x - radius, y, 0., job.plunge_feed)?;
        if job.entry == Entry::Plunge {
            for pass in passes(depth, job.step_down) {
                self.cut(x - radius, y, -pass, job.plunge_feed)?;
                if radius > 0. {
                    self.turn(x, y, radius, pass, pass)?;
                }
            }
            if radius > 0. {
                self.cut(x, y, -depth, job.entry_feed)?;
            }
        } else {
            if radius == 0. {
                return Err("helix requires a hole wider than the cutter".into());
            }
            self.helix(x, y, radius, 0., depth, job.step_down)?;
        }
        self.rapid(x, y)
    }

    fn helix(
        &mut self,
        x: f64,
        y: f64,
        radius: f64,
        start: f64,
        depth: f64,
        pitch: f64,
    ) -> Result<(), String> {
        let mut previous = start;
        for drop in passes(depth - start, pitch) {
            let pass = (start + drop).min(depth);
            self.turn(x, y, radius, previous, pass)?;
            previous = pass;
        }
        self.turn(x, y, radius, depth, depth)?;
        self.cut(x, y, -depth, self.job.entry_feed)
    }

    fn turn(&mut self, x: f64, y: f64, radius: f64, start: f64, end: f64) -> Result<(), String> {
        // Use the same angular divisions on adjacent rings. Limit chord error
        // at the outer wall to 0.01 mm before controller rounding.
        let outer = match self.job.operation {
            Operation::Drill { diameter, .. }
            | Operation::Grid { diameter, .. }
            | Operation::M4 { diameter, .. } => (diameter - self.job.tool_diameter) / 2.,
            _ => radius,
        };
        let mut segments = SEGMENTS;
        while outer * (1. - (std::f64::consts::PI / f64::from(segments)).cos()) > 0.01 {
            segments *= 2;
        }
        for i in 1..=segments {
            let fraction = f64::from(i) / f64::from(segments);
            let (sin, cos) = (std::f64::consts::TAU * fraction).sin_cos();
            let z = if i == segments {
                end
            } else {
                start + (end - start) * fraction
            };
            self.cut(x - radius * cos, y + radius * sin, -z, self.job.entry_feed)?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests;
