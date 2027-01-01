//! Machine-independent job and motion model. Dimensions in millimetres.
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Origin {
    Center,
    LowerLeft,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Axis {
    Horizontal,
    Vertical,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum Operation {
    Face {
        width: f64,
        length: f64,
        step_over: f64,
    },
    Drill {
        diameter: f64,
    },
    M4 {
        diameter: f64,
        countersink_depth: f64,
    },
    Slot {
        length: f64,
        axis: Axis,
    },
    Grid {
        diameter: f64,
        columns: u32,
        rows: u32,
        pitch_x: f64,
        pitch_y: f64,
    },
    Wasteboard {
        width: f64,
        length: f64,
        step_over: f64,
    },
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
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

const MAX_MOVES: usize = 200_000;
const M4_SHAFT: f64 = 4.75;
const SEGMENTS: u32 = 64;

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
///     operation: Operation::Drill { diameter: 5.0 }, origin: Origin::Center,
///     depth: 2.0, tool_diameter: 3.175, step_down: 0.3, clearance: 5.0,
///     feed: 400.0, entry_feed: 100.0, plunge_feed: 30.0,
/// })?;
/// assert_eq!(plan.moves.last().unwrap().z, 5.0);
/// # Ok::<(), String>(())
/// ```
pub fn plan(job: Job) -> Result<Plan, String> {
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
    let mut path = Plan {
        job,
        moves: Vec::new(),
    };
    match job.operation {
        Operation::Face {
            width,
            length,
            step_over,
        }
        | Operation::Wasteboard {
            width,
            length,
            step_over,
        } => {
            dimension("width", width)?;
            dimension("length", length)?;
            dimension("step over", step_over)?;
            if step_over >= job.tool_diameter {
                return Err("step over must be smaller than tool diameter".into());
            }
            let left = job.origin.start(width);
            let right = left + width;
            let bottom = job.origin.start(length);
            for depth in passes(job.depth, job.step_down) {
                for (row, offset) in std::iter::once(0.)
                    .chain(passes(length, step_over))
                    .enumerate()
                {
                    let y = bottom + offset;
                    path.rapid(right, y)?;
                    path.cut(right, y, -depth, job.plunge_feed)?;
                    path.cut(
                        left,
                        y,
                        -depth,
                        if row == 0 { job.entry_feed } else { job.feed },
                    )?;
                    path.rapid(left, y)?;
                }
            }
        }
        Operation::Slot { length, axis } => {
            dimension("slot length", length)?;
            let start = job.origin.start(length);
            let point = |pos| match axis {
                Axis::Horizontal => (pos, 0.),
                Axis::Vertical => (0., pos),
            };
            let (x, y) = point(start);
            let (end_x, end_y) = point(start + length);
            for depth in passes(job.depth, job.step_down) {
                path.rapid(x, y)?;
                path.cut(x, y, -depth, job.plunge_feed)?;
                path.cut(end_x, end_y, -depth, job.feed)?;
                path.rapid(end_x, end_y)?;
            }
        }
        Operation::Drill { diameter } => {
            job.check_hole(diameter)?;
            path.bore(0., 0., diameter, job.depth)?;
        }
        Operation::M4 {
            diameter,
            countersink_depth,
        } => {
            job.check_hole(M4_SHAFT)?;
            dimension("head diameter", diameter)?;
            dimension("countersink depth", countersink_depth)?;
            if countersink_depth >= job.depth {
                return Err("countersink depth must be less than total depth".into());
            }
            // The already-cleared shaft lets a single ring clear a wider recess.
            if diameter <= M4_SHAFT || diameter > M4_SHAFT + 2. * job.tool_diameter {
                return Err("head diameter must exceed 4.75 mm and fit within the shaft plus two tool diameters".into());
            }
            path.bore(0., 0., M4_SHAFT, job.depth)?;
            path.bore(0., 0., diameter, countersink_depth)?;
        }
        Operation::Grid {
            diameter,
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
            for row in 0..rows {
                for column in 0..columns {
                    path.bore(
                        job.origin.start(width) + f64::from(column) * pitch_x,
                        job.origin.start(length) + f64::from(row) * pitch_y,
                        diameter,
                        job.depth,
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
        if diameter < self.tool_diameter || diameter > 2. * self.tool_diameter {
            return Err("hole diameter must be between one and two tool diameters".into());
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

    fn bore(&mut self, x: f64, y: f64, diameter: f64, depth: f64) -> Result<(), String> {
        let job = self.job;
        let radius = (diameter - job.tool_diameter) / 2.;
        self.rapid(x - radius, y)?;
        if radius == 0. {
            for pass in passes(depth, job.step_down) {
                self.cut(x, y, -pass, job.plunge_feed)?;
            }
        } else {
            self.cut(x - radius, y, 0., job.plunge_feed)?;
            let mut previous = 0.;
            // Follow the descent with a full revolution to finish the bottom.
            for pass in passes(depth, job.step_down).chain(std::iter::once(depth)) {
                for i in 1..=SEGMENTS {
                    let fraction = f64::from(i) / f64::from(SEGMENTS);
                    let (sin, cos) = (std::f64::consts::TAU * fraction).sin_cos();
                    let z = if i == SEGMENTS {
                        pass
                    } else {
                        previous + (pass - previous) * fraction
                    };
                    self.cut(x - radius * cos, y + radius * sin, -z, job.entry_feed)?;
                }
                previous = pass;
            }
            self.cut(x, y, -depth, job.entry_feed)?;
        }
        self.rapid(x, y)
    }
}

#[cfg(test)]
mod tests;
