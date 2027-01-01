use super::*;

fn job(operation: Operation) -> Job {
    Job {
        operation,
        origin: Origin::Center,
        depth: 2.5,
        step_down: 1.,
        tool_diameter: 3.,
        clearance: 5.,
        feed: 400.,
        entry_feed: 100.,
        plunge_feed: 30.,
    }
}

fn movements(job: Job) -> Vec<Motion> {
    let moves = plan(job).unwrap().moves;
    assert_eq!(moves.first().unwrap().feed, None);
    assert_eq!(moves.last().unwrap().feed, None);
    assert!(moves.iter().any(|m| m.z == -job.depth && m.feed.is_some()));
    for (i, m) in moves.iter().enumerate() {
        assert!(m.x.is_finite() && m.y.is_finite());
        assert!((-job.depth..=job.clearance).contains(&m.z));
        if m.feed.is_none() {
            assert_eq!(m.z, job.clearance);
            if i > 0 && moves[i - 1].z < job.clearance {
                assert_eq!((moves[i - 1].x, moves[i - 1].y), (m.x, m.y));
            }
        }
    }
    moves
}

#[test]
fn face_covers_both_edges_and_finishes_partial_steps() {
    let moves = movements(job(Operation::Face {
        width: 10.,
        length: 5.,
        step_over: 2.,
    }));
    let cuts: Vec<_> = moves
        .iter()
        .filter(|m| m.x == -5. && m.z == -2.5)
        .map(|m| (m.y, m.feed))
        .collect();
    assert_eq!(
        cuts,
        [
            (-2.5, Some(100.)),
            (-0.5, Some(400.)),
            (1.5, Some(400.)),
            (2.5, Some(400.))
        ]
    );
    assert_eq!(moves[0].x, 5.);
}

#[test]
fn wasteboard_preserves_corner_origin_and_exact_step_depth() {
    let moves = movements(Job {
        origin: Origin::LowerLeft,
        depth: 2.,
        ..job(Operation::Wasteboard {
            width: 20.,
            length: 8.,
            step_over: 2.,
        })
    });
    assert_eq!((moves[0].x, moves[0].y), (20., 0.));
    assert!(moves.iter().any(|m| (m.x, m.y, m.z) == (0., 8., -2.)));
    assert!(moves.iter().all(|m| m.x >= 0. && m.y >= 0.));
}

#[test]
fn slot_length_measures_centre_travel_on_the_selected_axis() {
    for (axis, origin, from, to) in [
        (Axis::Horizontal, Origin::Center, (-5., 0.), (5., 0.)),
        (Axis::Vertical, Origin::LowerLeft, (0., 0.), (0., 10.)),
    ] {
        let moves = movements(Job {
            origin,
            ..job(Operation::Slot { length: 10., axis })
        });
        let plunges: Vec<_> = moves
            .iter()
            .filter(|m| m.feed == Some(30.))
            .map(|m| (m.x, m.y, m.z))
            .collect();
        assert_eq!(plunges, [-1., -2., -2.5].map(|z| (from.0, from.1, z)));
        assert!(
            moves
                .iter()
                .any(|m| (m.x, m.y) == to && m.z == -2.5 && m.feed == Some(400.))
        );
    }
}

#[test]
fn bore_compensates_for_tool_radius_and_finishes_at_depth() {
    let moves = movements(job(Operation::Drill { diameter: 5. }));
    assert!(moves.iter().all(|m| m.x.hypot(m.y) <= 1. + 1e-12));
    for (x, y) in [(-1., 0.), (1., 0.), (0., 1.), (0., -1.), (0., 0.)] {
        assert!(
            moves
                .iter()
                .any(|m| (m.x - x).abs() < 1e-12 && (m.y - y).abs() < 1e-12 && m.z == -2.5)
        );
    }
    assert!(
        moves
            .iter()
            .any(|m| m.z < 0. && m.z > -1. && m.feed == Some(100.))
    );
}

#[test]
fn m4_recess_is_shallower_than_the_shaft() {
    let moves = movements(job(Operation::M4 {
        diameter: 8.,
        countersink_depth: 1.2,
    }));
    for (depth, radius) in [(2.5, 0.875), (1.2, 2.5)] {
        let outer = moves
            .iter()
            .filter(|m| m.z <= -depth)
            .map(|m| m.x.hypot(m.y))
            .fold(0., f64::max);
        assert!((outer - radius).abs() < 1e-12);
    }
}

fn grid(columns: u32, rows: u32, pitch_x: f64) -> Operation {
    Operation::Grid {
        diameter: 3.,
        columns,
        rows,
        pitch_x,
        pitch_y: 8.,
    }
}

#[test]
fn grid_of_tool_sized_holes_plunges_at_each_centre() {
    for (origin, left, bottom) in [(Origin::Center, -10., -4.), (Origin::LowerLeft, 0., 0.)] {
        let moves = movements(Job {
            origin,
            ..job(grid(3, 2, 10.))
        });
        let holes: Vec<_> = moves
            .iter()
            .filter(|m| m.z == -2.5 && m.feed == Some(30.))
            .map(|m| (m.x, m.y))
            .collect();
        assert_eq!(holes.len(), 6);
        for x in [left, left + 10., left + 20.] {
            for y in [bottom, bottom + 8.] {
                assert!(holes.contains(&(x, y)));
            }
        }
    }
}

#[test]
fn invalid_geometry_or_rates_never_produce_partial_plans() {
    for op in [
        Operation::Drill { diameter: 2. },
        Operation::Drill { diameter: 6.1 },
        Operation::M4 {
            diameter: 4.75,
            countersink_depth: 1.,
        },
        Operation::M4 {
            diameter: 11.,
            countersink_depth: 1.,
        },
        Operation::M4 {
            diameter: 8.,
            countersink_depth: 2.5,
        },
        Operation::Face {
            width: 1.,
            length: 5.,
            step_over: 3.,
        },
        grid(0, 2, 10.),
        grid(1, 0, 10.),
        grid(2, 2, 2.),
        grid(u32::MAX, 1, 10.),
    ] {
        assert!(plan(job(op)).is_err(), "{op:?}");
    }
    let drill = job(Operation::Drill { diameter: 4. });
    assert!(
        plan(Job {
            origin: Origin::LowerLeft,
            ..drill
        })
        .is_err()
    );
    for invalid in [f64::NAN, f64::INFINITY, -1., 0., 0.0001] {
        assert!(
            plan(Job {
                feed: invalid,
                ..drill
            })
            .is_err()
        );
        assert!(
            plan(Job {
                clearance: invalid,
                ..drill
            })
            .is_err()
        );
        assert!(
            plan(Job {
                step_down: invalid,
                ..drill
            })
            .is_err()
        );
        assert!(
            plan(job(Operation::Slot {
                length: invalid,
                axis: Axis::Horizontal
            }))
            .is_err()
        );
    }
}

#[test]
fn huge_jobs_are_bounded() {
    assert!(
        plan(job(grid(500, 500, 10.)))
            .unwrap_err()
            .contains("200000")
    );
}

#[test]
fn decimal_step_down_does_not_repeat_the_last_cut() {
    let cuts = movements(Job {
        depth: 0.28,
        step_down: 0.04,
        ..job(Operation::Slot {
            axis: Axis::Horizontal,
            length: 12.,
        })
    });
    assert_eq!(cuts.iter().filter(|m| m.feed == Some(400.)).count(), 7);
}
