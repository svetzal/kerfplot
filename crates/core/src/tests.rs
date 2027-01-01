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
        entry: Entry::Auto,
        plunge_capable: false,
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
        if i > 0 && m.z < 0. && m.z < moves[i - 1].z && job.entry != Entry::Plunge {
            assert_ne!((m.x, m.y), (moves[i - 1].x, moves[i - 1].y));
        }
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
        helix_pitch: default_pitch(),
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
    assert!(moves.iter().any(|m| (m.x, m.y, m.z) == (5., -2.5, -2.5)));
    assert!(moves.iter().all(|m| m.x.abs() <= 5. && m.y.abs() <= 2.5));
}

#[test]
fn wasteboard_preserves_corner_origin_and_exact_step_depth() {
    let moves = movements(Job {
        origin: Origin::LowerLeft,
        depth: 2.,
        ..job(Operation::Wasteboard {
            width: 20.,
            length: 8.,
            helix_pitch: default_pitch(),
            step_over: 2.,
        })
    });
    assert!(moves.iter().any(|m| (m.x, m.y, m.z) == (20., 0., -2.)));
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
        for pair in moves.windows(2) {
            let (a, b) = (pair[0], pair[1]);
            if b.z < 0. && b.z < a.z {
                assert_eq!(b.feed, Some(100.));
                assert!(a.z - b.z <= 0.5);
            }
        }
        for depth in [-1., -2., -2.5] {
            for end in [from, to] {
                assert!(moves.iter().any(|m| (m.x, m.y) == end && m.z == depth));
            }
        }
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
        diameter: 4.,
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
            tool_diameter: 4.,
            entry: Entry::Plunge,
            plunge_capable: true,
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
            helix_pitch: default_pitch(),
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

#[test]
fn facing_enters_each_layer_on_the_inset_circle() {
    for op in [
        Operation::Face {
            width: 10.,
            length: 6.,
            helix_pitch: default_pitch(),
            step_over: 2.,
        },
        Operation::Wasteboard {
            width: 10.,
            length: 6.,
            helix_pitch: default_pitch(),
            step_over: 2.,
        },
    ] {
        let moves = movements(job(op));
        let mut drop = 0.;
        for pair in moves.windows(2) {
            let (a, b) = (pair[0], pair[1]);
            if b.z < 0. && b.z < a.z {
                assert!(((b.x - 4.7).hypot(b.y + 2.7) - 0.3).abs() < 1e-10);
                assert!(a.z - b.z <= 0.3 / 64. + 1e-12);
                drop += a.z - b.z;
            }
        }
        assert!((drop - 2.5).abs() < 1e-10);
    }
}

#[test]
fn entry_never_falls_back_to_plunging() {
    for op in [
        Operation::Drill { diameter: 3. },
        Operation::Face {
            width: 0.5,
            length: 2.,
            helix_pitch: default_pitch(),
            step_over: 1.,
        },
        Operation::Wasteboard {
            width: 2.,
            length: 0.5,
            helix_pitch: default_pitch(),
            step_over: 1.,
        },
    ] {
        assert!(plan(job(op)).is_err());
        assert!(
            plan(Job {
                plunge_capable: true,
                ..job(op)
            })
            .is_err()
        );
        assert!(
            plan(Job {
                entry: Entry::Plunge,
                ..job(op)
            })
            .is_err()
        );
        movements(Job {
            entry: Entry::Plunge,
            plunge_capable: true,
            ..job(op)
        });
    }
    assert!(
        plan(Job {
            entry: Entry::Ramp,
            ..job(grid(2, 2, 10.))
        })
        .is_err()
    );
    assert!(
        plan(Job {
            entry: Entry::Helix,
            ..job(Operation::Slot {
                length: 10.,
                axis: Axis::Vertical
            })
        })
        .is_err()
    );
}

#[test]
fn explicit_plunge_still_finishes_each_bore_layer() {
    let moves = movements(Job {
        entry: Entry::Plunge,
        plunge_capable: true,
        ..job(Operation::Drill { diameter: 5. })
    });
    for z in [-1., -2., -2.5] {
        assert!(moves.iter().any(|m| m.z == z && m.x == 1.));
    }
}

#[test]
fn grid_visits_each_column_in_cnc_gen_order() {
    let moves = movements(job(grid(2, 2, 10.)));
    let centres: Vec<_> = moves
        .windows(2)
        .filter(|m| m[0].z == -2.5 && m[1].feed.is_none())
        .map(|m| (m[0].x, m[0].y))
        .collect();
    assert_eq!(centres, [(-5., -4.), (-5., 4.), (5., -4.), (5., 4.)]);
}
