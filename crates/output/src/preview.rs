use super::checked;
use kerfplot_core::{Operation, Plan};
use std::fmt::Write;

/// Render a standalone, top-down SVG. Swept area projects the cutter at or below Z zero.
/// Overlapping passes share the same projection.
///
/// ```
/// use kerfplot_core::{Job,Operation,Origin,plan};
/// let job=Job{operation:Operation::Drill{diameter:5.,step_over:None},origin:Origin::Center,
/// depth:1.,step_down:1.,clearance:5.,tool_diameter:3.,feed:300.,entry_feed:100.,plunge_feed:30.,
/// entry: Default::default(), plunge_capable:false};
/// let image=kerfplot_output::svg(&plan(job)?)?;
/// assert!(image.starts_with("<svg"));
/// # Ok::<(), String>(())
/// ```
pub fn svg(plan: &Plan) -> Result<String, String> {
    let moves = checked(plan)?;
    let job = plan.job;
    let title = match job.operation {
        Operation::Face { width, length, .. } => format!("Face · {width} × {length} mm"),
        Operation::Wasteboard { width, length, .. } => {
            format!("Wasteboard · {width} × {length} mm")
        }
        Operation::Slot { length, .. } => format!("Slot · {length} mm travel"),
        Operation::Drill { diameter, .. } => format!("Drill · Ø {diameter} mm"),
        Operation::M4 { diameter, .. } => format!("M4 · Ø {diameter} mm recess"),
        Operation::Grid {
            columns,
            rows,
            diameter,
            ..
        } => format!("Grid · {columns} × {rows} · Ø {diameter} mm"),
    };
    Ok(render(&moves, title, job.tool_diameter, job.depth))
}
pub(super) fn render(moves: &[super::Motion], title: String, tool: f64, depth: f64) -> String {
    let r = tool / 2.;
    let (mut left, mut bottom, mut right, mut top) = (0_f64, 0_f64, 0_f64, 0_f64);
    for m in moves {
        left = left.min(m.x - r);
        right = right.max(m.x + r);
        bottom = bottom.min(m.y - r);
        top = top.max(m.y + r);
    }
    let scale = (840. / (right - left)).min(410. / (top - bottom));
    let ox = 500. - (left + right) * scale / 2.;
    let oy = 336. + (bottom + top) * scale / 2.;
    let width = tool * scale;
    let mut cut = String::new();
    let mut travel = String::new();
    let mut arrows = String::new();
    let mut count = 0;
    for pair in moves.windows(2) {
        let (a, b) = (pair[0], pair[1]);
        let (x, y) = (ox + a.x * scale, oy - a.y * scale);
        let (u, v) = (ox + b.x * scale, oy - b.y * scale);
        let cutting = b.feed.is_some() && a.z.min(b.z) < 0.;
        let path = if cutting { &mut cut } else { &mut travel };
        write!(path, "M{x:.3} {y:.3}L{u:.3} {v:.3}").expect("writing to a String cannot fail");
        if cutting && count < 80 && (u - x).hypot(v - y) > 34.0 {
            let angle = (v - y).atan2(u - x).to_degrees();
            write!(arrows,r#"<path transform="translate({:.2} {:.2}) rotate({angle:.2})" d="M-4 -3L2 0L-4 3"/>"#,(x+u)/2.,(y+v)/2.).expect("writing to a String cannot fail");
            count += 1;
        }
    }

    format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" xmlns:xlink="http://www.w3.org/1999/xlink" viewBox="0 0 1000 670" width="1000" height="670" role="img" aria-labelledby="title description">
<title id="title">{title}</title><desc id="description">Kerfplot XY toolpath in millimetres, positive Y up. Projection only. Check stock and fixture clearance separately.</desc>
<defs>
 <pattern id="dots" width="16" height="16" patternUnits="userSpaceOnUse"><circle cx="8" cy="8" r="1" fill="#d4e0e0"/></pattern>
 <path id="cut" d="{cut}"/>
</defs>
<rect width="1000" height="670" fill="#f6f9f8"/>
<rect width="1000" height="96" fill="#102f39"/>
<g font-family="system-ui,sans-serif">
<text x="36" y="32" font-size="13" letter-spacing="3" fill="#89dad1">KERFPLOT / XY PREVIEW</text>
<text x="36" y="72" font-size="27" font-weight="600" fill="white">{title}</text>
<text x="965" y="62" font-size="17" text-anchor="end" fill="white">Tool Ø {tool} mm · Depth {depth} mm</text>
<rect y="96" width="1000" height="480" fill="url(#dots)"/>
<path d="M0 {oy}H1000M{ox} 96V576" stroke="#96afb3" stroke-dasharray="3 4"/>
<use xlink:href="#cut" stroke="#a0e4d8" stroke-width="{width}" stroke-linecap="round" fill="none"/>
<use xlink:href="#cut" stroke="#086d68" stroke-width="1.2" fill="none"/>
<g stroke="#064d51" stroke-width="1.8" fill="none">{arrows}</g>
<path d="{travel}" fill="none" stroke="#b25012" stroke-width="2" stroke-dasharray="6 5"/>
<g transform="translate({ox} {oy})" stroke="#842652" stroke-width="2"><circle r="6" fill="white"/><path d="M-10 0H10M0 -10V10"/></g>
<g fill="#183841" font-size="15">
<text x="986" y="{oy}" dy="-7" text-anchor="end">+X</text>
<text x="{ox}" dx="8" y="118">+Y</text>
<text x="36" y="602">X {left:.3} … {right:.3} mm</text>
<text x="360" y="602">Y {bottom:.3} … {top:.3} mm</text>
<text x="965" y="602" text-anchor="end">Work view · Includes tool radius</text>
<path d="M0 617H1000" stroke="#cddcdb"/>
<path d="M36 643H72" stroke="#a0e4d8" stroke-width="13"/><text x="85" y="648">Swept area</text>
<path d="M260 643H296m-6 -5l6 5 -6 5" fill="none" stroke="#086d68" stroke-width="2"/><text x="310" y="648">Cut direction</text>
<path d="M508 643H544" stroke="#b25012" stroke-width="2" stroke-dasharray="6 5"/><text x="557" y="648">Travel</text>
<circle cx="765" cy="643" r="6" stroke="#842652" stroke-width="2" fill="white"/><text x="784" y="648">Work origin</text>
</g></g></svg>
"##
    )
}
