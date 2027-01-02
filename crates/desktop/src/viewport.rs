//! Orthographic camera. Work Y points up in the plan view.
use super::*;

pub fn point(m: &Motion) -> Pos2 {
    pos2(m.x as f32, -m.y as f32)
}

pub struct View {
    pan: Vec2,
    zoom: f32,
    top: bool,
    yaw: f32,
    elevation: f32,
    isolate: bool,
}
impl Default for View {
    fn default() -> Self {
        Self {
            pan: Vec2::ZERO,
            zoom: 1.,
            top: false,
            yaw: 0.48,
            elevation: 0.48,
            isolate: false,
        }
    }
}
impl View {
    fn controls(&mut self, ui: &mut Ui) {
        if ui.selectable_label(!self.top, "3D").clicked() {
            self.top = false;
            self.fit();
        }
        if ui.selectable_label(self.top, "Top").clicked() {
            self.top = true;
            self.fit();
        }
        if ui.button("Fit view").clicked() {
            self.fit();
        }
        if ui.button("Reset").clicked() {
            *self = Self::default();
        }
        if !self.top {
            ui.separator();
            if ui
                .checkbox(&mut self.isolate, "Isolate current cut")
                .changed()
            {
                self.fit();
            }
        }
    }
    fn fit(&mut self) {
        self.pan = Vec2::ZERO;
        self.zoom = 1.;
    }

    fn zoom_at(&mut self, offset: Vec2, factor: f32) {
        let next = (self.zoom * factor).clamp(0.25, 80.);
        self.pan = offset + (self.pan - offset) * (next / self.zoom);
        self.zoom = next;
    }
}

struct Camera {
    right: Vec2,
    down: Vec2,
    up: f32,
}

impl Camera {
    fn new(view: &View) -> Self {
        if view.top {
            return Self {
                right: Vec2::X,
                down: Vec2::Y,
                up: 0.,
            };
        }
        let (sin, cos) = view.yaw.sin_cos();
        let (rise, run) = view.elevation.sin_cos();
        Self {
            right: vec2(cos, sin),
            down: vec2(-sin, cos) * rise,
            up: run,
        }
    }
    fn project(&self, pos: Pos2, z: f32) -> Pos2 {
        pos2(
            self.right.dot(pos.to_vec2()),
            self.down.dot(pos.to_vec2()) - z * self.up,
        )
    }
    fn depth(&self, m: &Motion) -> f32 {
        let forward = vec2(-self.right.y, self.right.x);
        forward.dot(point(m).to_vec2()) * self.up + m.z as f32 * self.down.dot(forward)
    }
}

// A feed run is bounded by clearance moves. On a retract keep the cut just finished.
fn cut_range(moves: &[Motion], index: usize) -> std::ops::Range<usize> {
    let anchor = if moves[index].feed.is_none() && index > 0 && moves[index - 1].feed.is_some() {
        index - 1
    } else {
        index
    };
    let start = if moves[anchor].feed.is_some() {
        moves[..anchor]
            .iter()
            .rposition(|m| m.feed.is_none())
            .map_or(0, |i| i + 1)
    } else {
        anchor + 1
    };
    let end = start
        + moves[start..]
            .iter()
            .take_while(|m| m.feed.is_some())
            .count();
    start..end
}

pub fn draw(ui: &mut Ui, c: &mut Inspection, selected: usize) {
    Frame::new()
        .inner_margin(Margin::symmetric(14, 8))
        .fill(INK)
        .show(ui, |ui| {
            *ui.visuals_mut() = Visuals::dark();
            ui.visuals_mut().selection.bg_fill = Color32::from_rgb(23, 98, 100);
            ui.visuals_mut().widgets.inactive.weak_bg_fill = Color32::from_rgb(37, 57, 75);
            ui.horizontal_wrapped(|ui| c.view.controls(ui));
        });
    let (rect, response) = ui.allocate_exact_size(ui.available_size(), Sense::drag());
    let p = ui.painter_at(rect);
    let view = &mut c.view;
    let drag = response.drag_delta();
    if view.top || ui.input(|i| i.modifiers.shift) || response.dragged_by(PointerButton::Secondary)
    {
        view.pan += drag;
    } else {
        view.yaw += drag.x * 0.008;
        view.elevation = (view.elevation + drag.y * 0.008).clamp(-1.55, 1.55);
    }
    if response.hovered()
        && let Some(pos) = response.hover_pos()
    {
        let factor = ui.input(|i| i.zoom_delta() * (i.smooth_scroll_delta.y * 0.004).exp());
        view.zoom_at(pos - rect.center(), factor);
    }
    let isolated = !view.top && view.isolate;
    let range = if isolated {
        cut_range(&c.moves, c.index)
    } else {
        0..c.moves.len()
    };
    let moves = &c.moves[range.clone()];
    // A link between two operations belongs to neither. Playback still
    // determines the hue of every segment, including the selected ones.
    let focus = (!isolated && c.operations.len() > 1).then(|| &c.operations[selected]);
    let highlighted = |i: usize| focus.is_some_and(|op| op.contains(&i) && op.contains(&(i + 1)));
    let stroke = |i: usize, width: f32, color: Color32| {
        if highlighted(i) {
            Stroke::new(
                width + if view.top || i >= c.index { 0.7 } else { 0. },
                color.lerp_to_gamma(Color32::WHITE, if i >= c.index { 0.17 } else { 0. }),
            )
        } else if focus.is_some() {
            Stroke::new(width * 0.82, color.lerp_to_gamma(INK, 0.42))
        } else {
            Stroke::new(width, color)
        }
    };
    let camera = Camera::new(view);
    let mut plane = Rect::NOTHING;
    let mut frame = Rect::NOTHING;
    let r = c.tool_diameter as f32 / 2.;
    for m in moves {
        let pos = point(m);
        plane.extend_with(pos);
        frame.extend_with(camera.project(pos, m.z as f32));
    }
    plane = plane.expand(r);
    frame = frame.expand(r);
    let scale = ((rect.size() - Vec2::splat(120.)).max(Vec2::splat(1.)) / frame.size()).min_elem()
        * view.zoom;
    let project = |pos: Pos2, z: f32| {
        rect.center() + view.pan + (camera.project(pos, z) - frame.center()) * scale
    };
    let zero = project(Pos2::ZERO, 0.);
    let step = 10_f32.powf(
        (16. / scale)
            .max(plane.size().max_elem() / 512.)
            .log10()
            .ceil(),
    );
    let grid = Stroke::new(1., Color32::from_rgb(38, 57, 75));
    let margin = plane.size().max_elem() * 0.12;
    let surface = plane.expand(margin);
    for axis in 0..2 {
        let first = (surface.min[axis] / step).ceil();
        let count = ((surface.max[axis] / step).floor() - first + 1.) as usize;
        for i in 0..count {
            let mut a = surface.min;
            let mut b = surface.max;
            a[axis] = (first + i as f32) * step;
            b[axis] = a[axis];
            p.line_segment([project(a, 0.), project(b, 0.)], grid);
        }
    }
    let at = |m: &Motion| project(point(m), m.z as f32);
    let font = FontId::monospace(13.);
    let travel = Color32::from_rgb(160, 165, 241);
    let cursor = at(&c.moves[c.index]);
    if !view.top {
        let mut segments: Vec<_> = moves.windows(2).enumerate().collect();
        segments.sort_by_cached_key(|(i, pair)| {
            let depth = camera.depth(&pair[0]) + camera.depth(&pair[1]);
            (
                highlighted(*i + range.start),
                (depth * scale * 2.).round() as i32,
            )
        });
        let mut near = f32::NEG_INFINITY;
        let mut far = f32::INFINITY;
        for m in moves {
            let d = camera.depth(m);
            near = near.max(d);
            far = far.min(d);
        }
        for (i, pair) in segments {
            let [a, b] = [&pair[0], &pair[1]];
            let future = i + range.start >= c.index;
            let travel = b.feed.is_none() || a.z.min(b.z) >= 0.;
            let color = if future {
                Color32::from_rgb(60, 82, 101)
            } else if travel {
                Color32::from_rgb(155, 152, 232)
            } else if b.z < a.z {
                GOLD
            } else {
                TEAL
            };
            let distance = (near - camera.depth(a)) / (near - far).max(0.001);
            let color = if future {
                color
            } else {
                color.gamma_multiply(1. - 0.55 * distance)
            };
            p.line_segment(
                [at(a), at(b)],
                stroke(
                    i + range.start,
                    if travel || future { 1.2 } else { 2.0 },
                    color,
                ),
            );
        }
        if range.contains(&c.index) {
            p.circle_filled(cursor, 5., INK);
            p.circle_stroke(cursor, 5., (2., GOLD));
        }
        let base = rect.left_bottom() + vec2(56., -54.);
        for (axis, pos, z, color) in [
            ("X", Pos2::new(1., 0.), 0., Color32::LIGHT_RED),
            ("Y", pos2(0., -1.), 0., TEAL),
            ("Z", Pos2::ZERO, 1., GOLD),
        ] {
            let v = camera.project(pos, z).to_vec2();
            p.line_segment([base, base + v * 29.], (2., color));
            p.text(
                base + v * 41.,
                Align2::CENTER_CENTER,
                axis,
                FontId::monospace(13.),
                color,
            );
        }
    } else {
        let radius = scale * c.tool_diameter as f32 / 2.;
        let faint = Color32::from_rgb(63, 86, 105);
        for layer in [None, Some(false), Some(true)] {
            if layer == Some(true) && focus.is_none() {
                break;
            }
            for (i, pair) in c.moves.windows(2).enumerate() {
                let (a, b) = (&pair[0], &pair[1]);
                let line = [at(a), at(b)];
                let cut = b.feed.is_some() && a.z.min(b.z) < 0.;
                if layer.is_none() {
                    if cut && i < c.index {
                        let fill = if focus.is_some() && !highlighted(i) {
                            Color32::from_rgb(19, 51, 65)
                        } else {
                            Color32::from_rgb(22, 76, 84)
                        };
                        p.line_segment(line, Stroke::new(2. * radius, fill));
                        if i == 0 || a.z >= 0. {
                            p.circle_filled(line[0], radius, fill);
                        }
                        if i + 1 == c.index
                            || line[0].distance(line[1]) > radius
                            || a.z == b.z && radius > 2.
                        {
                            p.circle_filled(line[1], radius, fill);
                        }
                    }
                } else if Some(highlighted(i)) == layer {
                    let color = if i >= c.index {
                        faint
                    } else if !cut {
                        travel
                    } else if b.z < a.z {
                        GOLD
                    } else {
                        TEAL
                    };
                    p.line_segment(line, stroke(i, 1.5, color));
                }
            }
        }

        p.circle_stroke(cursor, radius, Stroke::new(2., GOLD));
        p.circle_filled(cursor, 3., GOLD);
    }
    if !isolated {
        p.line_segment(
            [zero - Vec2::X * 9., zero + Vec2::X * 9.],
            (1.5, Color32::WHITE),
        );
        p.line_segment(
            [zero - Vec2::Y * 9., zero + Vec2::Y * 9.],
            (1.5, Color32::WHITE),
        );
        p.text(
            zero + vec2(8., 8.),
            Align2::LEFT_TOP,
            "0,0",
            font.clone(),
            Color32::WHITE,
        );
    }
    let hint = if view.top {
        "Drag to pan    /    Scroll to zoom"
    } else {
        "Drag to orbit    /    Shift-drag to pan    /    Scroll to zoom"
    };
    let text = p.layout_no_wrap(
        hint.to_owned(),
        FontId::proportional(14.),
        Color32::from_rgb(175, 195, 211),
    );
    let at = rect.right_bottom() - text.size() - vec2(14., 10.);
    p.rect_filled(Rect::from_min_size(at, text.size()).expand(5.), 4., INK);
    p.galley(at, text, Color32::WHITE);
    p.rect_filled(rect.with_max_y(rect.top() + 38.), 0., INK);
    for (i, (label, color)) in [
        ("CUT", TEAL),
        ("ENTRY", GOLD),
        ("TRAVEL", travel),
        ("AHEAD", Color32::GRAY),
    ]
    .iter()
    .enumerate()
    {
        let at = rect.min + vec2(20. + i as f32 * 92., 19.);
        p.circle_filled(at, 4., *color);
        p.text(
            at + vec2(10., 0.),
            Align2::LEFT_CENTER,
            label,
            font.clone(),
            *color,
        );
    }
    p.text(
        rect.right_top() + vec2(-16., 19.),
        Align2::RIGHT_CENTER,
        format!("Grid {step} mm"),
        font,
        Color32::LIGHT_GRAY,
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn inspect_one_helix_from_approach_through_retract() {
        let job = Desktop::sample().current.unwrap();
        let m = &job.moves;
        let first = cut_range(m, 0);
        assert_eq!(first.start, 1);
        assert_eq!(cut_range(m, first.end), first);
        let second = cut_range(m, first.end + 1);
        assert!(second.start > first.end);
        assert_ne!(m[first.start].y, m[second.start].y);
        let ring = &m[first];
        assert!(ring.iter().all(|m| m.feed.is_some()));
        let start = &ring[0];
        let next = ring
            .iter()
            .find(|m| m.x == start.x && m.y == start.y && m.z < 0.)
            .unwrap();
        let mut view = View::default();
        let height = |v: &View| {
            let camera = Camera::new(v);
            camera.project(point(next), next.z as f32).y - camera.project(point(start), 0.).y
        };
        let rise = height(&view);
        assert!(rise > 0.);
        // Edge-on, the 0.3 mm pitch must span the same distance as 0.3 mm in X.
        view.elevation = 0.;
        view.yaw = 0.;
        let width = Camera::new(&view).project(pos2(0.3, 0.), 0.).x;
        assert!((height(&view) - width).abs() < 0.00001);
        view.top = true;
        assert_eq!(height(&view), 0.);
        assert_eq!(next.z, -0.3);
    }

    #[test]
    fn top_view_restores_the_full_sweep_without_moving_playback() {
        let mut c = Desktop::sample().current.unwrap();
        c.view.isolate = true;
        let ctx = Context::default();
        let index = c.index;
        let footprint = |job: &mut Inspection| {
            let mut output = ctx.run_ui(
                RawInput {
                    time: Some(0.),
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(800., 600.))),
                    ..Default::default()
                },
                |ui| draw(ui, job, 0),
            );
            output.textures_delta.clear();
            output.shapes.iter().any(|s|matches!(&s.shape,Shape::Circle(circle) if circle.fill==Color32::from_rgb(22,76,84)))
        };
        assert!(!footprint(&mut c));
        c.view.top = true;
        assert!(footprint(&mut c));
        assert_eq!(index, c.index);
    }

    #[test]
    fn zoom_keeps_the_selected_work_point_under_the_pointer() {
        let mut view = View {
            pan: vec2(20., -10.),
            ..View::default()
        };
        let cursor = vec2(120., 90.);
        let work = (cursor - view.pan) / view.zoom;
        for factor in [2., 100., 0.0001] {
            view.zoom_at(cursor, factor);
            assert_eq!(view.pan + work * view.zoom, cursor);
        }
    }

    #[test]
    fn focus_moves_between_bores_without_seeking_or_colouring_future_cuts() {
        let program =
            serde_json::from_str(include_str!("../../../examples/part.kerfplot")).unwrap();
        let mut job = Inspection::build(&program).unwrap();
        let ctx = Context::default();
        let render = |job: &mut Inspection, selected| {
            let mut frame = ctx.run_ui(
                RawInput {
                    time: Some(0.),
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(800., 600.))),
                    ..Default::default()
                },
                |ui| draw(ui, job, selected),
            );
            frame.textures_delta.clear();
            let mut brightness = [0_u8; 2];
            let mut cursor = None;
            for item in frame.shapes {
                match item.shape {
                    Shape::LineSegment {
                        points: [a, b],
                        stroke,
                    } if a.distance(b) < 6.
                        && a.y > 100.
                        && a.y < 490.
                        && (a.x - 400.).abs() > 180. =>
                    {
                        let k = usize::from(a.x > 400.);
                        let color = stroke.color;
                        if job.index == 0 {
                            assert!(color.r() <= color.g() && color.g() <= color.b());
                        }
                        brightness[k] = brightness[k].max(color.g());
                    }
                    Shape::Circle(circle) if circle.stroke.color == GOLD => {
                        cursor = Some(circle.center)
                    }
                    _ => {}
                }
            }
            (brightness, cursor.unwrap())
        };
        for top in [false, true] {
            job.view.top = top;
            for index in [0, job.moves.len() - 1] {
                job.seek(index);
                let (left, cursor) = render(&mut job, 0);
                let (right, after) = render(&mut job, 1);
                assert!(
                    left[0] > right[0] && right[1] > left[1],
                    "{top} {index} {left:?} {right:?}"
                );
                assert_eq!(cursor, after);
                assert_eq!(job.index, index);
            }
        }
    }
}
