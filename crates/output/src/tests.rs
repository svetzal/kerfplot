use super::*;
use kerfplot_core::{Axis, Job, Operation, Origin};
fn slot() -> Plan {
    let job = Job {
        operation: Operation::Slot {
            length: 10.,
            axis: Axis::Horizontal,
        },
        origin: Origin::Center,
        depth: 1.,
        step_down: 1.,
        clearance: 5.,
        tool_diameter: 3.,
        feed: 300.,
        entry_feed: 100.,
        entry: kerfplot_core::Entry::Plunge,
        plunge_capable: true,
        plunge_feed: 30.,
    };
    let motion = |x, z, feed| Motion { x, y: 0., z, feed };
    Plan {
        job,
        moves: vec![
            motion(-5., 5., None),
            motion(-5., -1., Some(30.)),
            motion(5., -1., Some(300.)),
            motion(5., 5., None),
        ],
    }
}
#[test]
fn clearance_before_positioning_and_after_cut() {
    let code = gcode(&slot()).unwrap();
    assert!(code.ends_with("G21\nG90\nM5\nG0 Z5.000\nG0 X-5.000 Y0.000\nM3 P100\nG4 S2\nG1 X-5.000 Y0.000 Z-1.000 F30.000\nG1 X5.000 Y0.000 Z-1.000 F300.000\nG0 X5.000 Y0.000 Z5.000\nM5\n"));
}
#[test]
fn preview_includes_tool_radius_and_origin() {
    let image = svg(&slot()).unwrap();
    for label in [
        "Slot · 10 mm",
        "X -6.500 … 6.500 mm",
        "Y -1.500 … 1.500 mm",
        "Work origin",
        "rotate(0.00)",
        "M176.923 336.000L823.077 336.000",
    ] {
        assert!(image.contains(label), "{label}");
    }
}
#[test]
fn reject_unsafe_plans() {
    let cases: [fn(&mut Plan); 11] = [
        |p| p.moves.clear(),
        |p| p.moves[1].x = f64::NAN,
        |p| p.moves[1].z = -1.1,
        |p| p.moves[1].feed = Some(0.00001),
        |p| p.moves[0].feed = Some(20.),
        |p| p.moves[3].feed = Some(20.),
        |p| p.moves[3].y = 1.,
        |p| p.moves[0].z = 0.,
        |p| p.job.depth = 2.,
        |p| p.job.clearance = 0.0001,
        |p| p.job.depth = 0.0001,
    ];
    for change in cases {
        let mut p = slot();
        change(&mut p);
        assert!(gcode(&p).is_err());
        assert!(svg(&p).is_err());
    }
}

#[test]
fn rounded_descent_needs_explicit_permission() {
    let mut p = slot();
    p.moves[1].x += 0.0001;
    p.job.plunge_capable = false;
    assert!(gcode(&p).is_err());
    p.job.plunge_capable = true;
    p.job.entry = kerfplot_core::Entry::Ramp;
    assert!(validate(&p).is_err());
    assert!(svg(&p).is_err());
    assert!(gcode(&p).is_err());
}
