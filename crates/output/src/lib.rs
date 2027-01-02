//! File adapters for experimental Snapmaker milling programs and their XY previews.
//! Neither output establishes travel limits, stock placement or clamp clearance.
use kerfplot_core::{Motion, Plan};
use std::fmt::Write;

mod preview;
pub use preview::svg;

fn rounded(v: f64) -> f64 {
    (v * 1000.).round() / 1000.
}

/// Validate the motion handed to the controller, including its limited precision.
pub fn checked(plan: &Plan) -> Result<Vec<Motion>, String> {
    let job = plan.job;
    let clearance = rounded(job.clearance);
    let depth = rounded(job.depth);
    if ![
        job.clearance,
        job.depth,
        job.tool_diameter,
        job.step_down,
        job.feed,
        job.entry_feed,
        job.plunge_feed,
    ]
    .into_iter()
    .all(|v| (0.001..=1_000_000.).contains(&v))
    {
        return Err("Invalid tool, depth, clearance, step-down or feed".into());
    }
    if !(3..=200_000).contains(&plan.moves.len()) {
        return Err("Expected 3 to 200000 moves including approach and retract".into());
    }
    let mut moves: Vec<Motion> = Vec::with_capacity(plan.moves.len());
    let mut reached_depth = false;
    for (i, m) in plan.moves.iter().enumerate() {
        if ![m.x, m.y].into_iter().all(|v| v.abs() <= 1_000_000.)
            || !(-job.depth..=job.clearance).contains(&m.z)
            || m.feed.is_some_and(|v| !(0.001..=1_000_000.).contains(&v))
        {
            return Err(format!("Invalid coordinate or feed at move {}", i + 1));
        }
        let next = Motion {
            x: rounded(m.x),
            y: rounded(m.y),
            z: rounded(m.z),
            feed: m.feed.map(rounded),
        };
        if next.feed.is_none() {
            if next.z != clearance
                || moves.last().is_some_and(|prev| {
                    prev.z < clearance && (next.x != prev.x || next.y != prev.y)
                })
            {
                return Err(format!(
                    "Rapid move {} requires a vertical retract before XY travel",
                    i + 1
                ));
            }
        } else {
            if i == 0 || i + 1 == plan.moves.len() {
                return Err("Start and end at clearance with a rapid".into());
            }
            let prev = moves[i - 1];
            if next.z < 0.
                && next.z < prev.z
                && next.x == prev.x
                && next.y == prev.y
                && !(job.entry == kerfplot_core::Entry::Plunge && job.plunge_capable)
            {
                return Err(format!(
                    "vertical cutting descent at move {} at output precision",
                    i + 1
                ));
            }
            reached_depth |= next.z == -depth;
        }
        moves.push(next);
    }
    if !reached_depth {
        return Err("No feed move reaches the requested depth".into());
    }
    Ok(moves)
}

/// Check the planned moves against the same precision and rapid rules as both outputs.
///
/// ```
/// use kerfplot_core::{Job,Operation,Origin,plan};
/// let job=Job{operation:Operation::Drill{ step_over:None,diameter:5.},origin:Origin::Center,
/// depth:1.,step_down:1.,clearance:5.,tool_diameter:3.,feed:300.,entry_feed:100.,plunge_feed:30.,
/// entry: Default::default(), plunge_capable:false};
/// let mut path=plan(job)?;
/// path.moves.clear();
/// assert!(kerfplot_output::validate(&path).is_err());
/// # Ok::<(), String>(())
/// ```
pub fn validate(plan: &Plan) -> Result<(), String> {
    checked(plan).map(drop)
}

/// Render absolute millimetre G-code with the spindle sequence from cnc-gen.
/// The first XY position is approached only after raising Z to work clearance.
///
/// ```
/// use kerfplot_core::{Axis,Job,Operation,Origin,plan};
/// let job=Job{operation:Operation::Slot{length:10.,axis:Axis::Horizontal},
/// origin:Origin::Center,depth:1.,step_down:1.,clearance:5.,tool_diameter:3.,
/// feed:300.,entry_feed:100.,plunge_feed:30.,
/// entry: Default::default(), plunge_capable:false};
/// let program=kerfplot_output::gcode(&plan(job)?)?;
/// assert!(program.ends_with("M5\n"));
/// # Ok::<(), String>(())
/// ```
pub fn gcode(plan: &Plan) -> Result<String, String> {
    Ok(render_gcode(&checked(plan)?))
}
fn render_gcode(moves: &[Motion]) -> String {
    let first = moves[0];
    let mut code = format!(
        "; Kerfplot | EXPERIMENTAL | Snapmaker A350 CNC\n; Check work zero, clearance, travel, spindle and feeds before use\nG21\nG90\nM5\nG0 Z{:.3}\nG0 X{:.3} Y{:.3}\nM3 P100\nG4 S2\n",
        first.z, first.x, first.y
    );
    for m in &moves[1..] {
        let (x, y, z) = (m.x, m.y, m.z);
        match m.feed {
            Some(f) => writeln!(code, "G1 X{x:.3} Y{y:.3} Z{z:.3} F{f:.3}"),
            None => writeln!(code, "G0 X{x:.3} Y{y:.3} Z{z:.3}"),
        }
        .expect("writing to a String cannot fail");
    }
    code.push_str("M5\n");
    code
}

#[cfg(test)]
mod tests;

/// A complete, controller-precision path for one cutter.
pub struct ProgramPath {
    moves: Vec<Motion>,
    tool: f64,
    depth: f64,
    operations: Vec<std::ops::Range<usize>>,
}

impl ProgramPath {
    pub fn moves(&self) -> &[Motion] {
        &self.moves
    }
    /// Move ranges include each operation's approach and final retract.
    pub fn into_parts(self) -> (Vec<Motion>, Vec<std::ops::Range<usize>>) {
        (self.moves, self.operations)
    }
    pub fn gcode(&self) -> String {
        render_gcode(&self.moves)
    }
    pub fn svg(&self) -> String {
        preview::render(
            &self.moves,
            format!("Part · {} operations", self.operations.len()),
            self.tool,
            self.depth,
        )
    }
}

/// Translate before rounding. Keep both the retract and the next approach.
pub fn compile(program: &kerfplot_core::Program) -> Result<ProgramPath, String> {
    use kerfplot_core::{MAX_MOVES, plan};
    if program.version != 1 {
        return Err(format!("Unsupported document version {}", program.version));
    }
    if program.operations.is_empty() {
        return Err("Add an operation to preview this part.".into());
    }
    let mut moves = Vec::new();
    let mut operations = Vec::new();
    let mut depth = 0_f64;
    for (i, cut) in program.operations.iter().enumerate() {
        let context = |reason: String| format!("Operation {}: {reason}", i + 1);
        let mut path = plan(program.job(*cut)).map_err(context)?;
        if moves.len() + path.moves.len() > MAX_MOVES {
            return Err(context(format!("Part exceeds {MAX_MOVES} moves")));
        }
        for m in &mut path.moves {
            m.x += cut.x;
            m.y += cut.y;
        }
        let start = moves.len();
        moves.extend(checked(&path).map_err(context)?);
        operations.push(start..moves.len());
        depth = depth.max(cut.depth);
    }
    Ok(ProgramPath {
        moves,
        depth,
        tool: program.tool_diameter,
        operations,
    })
}
