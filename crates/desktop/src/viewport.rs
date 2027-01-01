//! Top-down work coordinates. Screen Y increases downwards.
use super::*;

pub fn point(m: &Motion) -> Pos2 {
    pos2(m.x as f32, -m.y as f32)
}

pub struct View {
    pan: Vec2,
    zoom: f32,
}
impl Default for View {
    fn default() -> Self {
        Self {
            pan: Vec2::ZERO,
            zoom: 1.,
        }
    }
}
impl View {
    fn zoom_at(&mut self, offset: Vec2, factor: f32) {
        let next = (self.zoom * factor).clamp(0.25, 80.);
        self.pan = offset + (self.pan - offset) * (next / self.zoom);
        self.zoom = next;
    }
}

pub fn draw(ui: &mut Ui, c: &mut Inspection) {
    let (rect, response) = ui.allocate_exact_size(ui.available_size(), Sense::drag());
    let p = ui.painter_at(rect);
    let view = &mut c.view;
    view.pan += response.drag_delta();
    if response.hovered()
        && let Some(pos) = response.hover_pos()
    {
        let factor = ui.input(|i| i.zoom_delta() * (i.smooth_scroll_delta.y * 0.004).exp());
        view.zoom_at(pos - rect.center(), factor);
    }
    let scale = ((rect.size() - Vec2::splat(120.)) / c.bounds.size()).min_elem() * view.zoom;
    let project = |pos: Pos2| rect.center() + view.pan + (pos - c.bounds.center()) * scale;
    let zero = project(Pos2::ZERO);
    let step = 10_f32.powf((24. / scale).log10().ceil());
    let spacing = step * scale;
    let grid = Stroke::new(1., Color32::from_rgb(35, 52, 69));
    for (start, end, origin, vertical) in [
        (rect.left(), rect.right(), zero.x, true),
        (rect.top(), rect.bottom(), zero.y, false),
    ] {
        let first = start + (origin - start).rem_euclid(spacing);
        for i in 0..=((end - start) / spacing) as usize {
            let v = first + i as f32 * spacing;
            if vertical {
                p.vline(v, rect.y_range(), grid);
            } else {
                p.hline(rect.x_range(), v, grid);
            }
        }
    }
    let radius = scale * c.job.tool_diameter as f32 / 2.;
    let faint = Color32::from_rgb(63, 86, 105);
    let travel = Color32::from_rgb(160, 165, 241);
    for sweep in [true, false] {
        for (i, pair) in c.moves.windows(2).enumerate() {
            let (a, b) = (&pair[0], &pair[1]);
            let line = [project(point(a)), project(point(b))];
            let cut = b.feed.is_some() && a.z.min(b.z) < 0.;
            if sweep {
                if cut && i < c.index {
                    let fill = Color32::from_rgb(22, 76, 84);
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
            } else {
                let color = if i >= c.index {
                    faint
                } else if !cut {
                    travel
                } else if b.z < a.z {
                    GOLD
                } else {
                    TEAL
                };
                p.line_segment(line, Stroke::new(1.5, color));
            }
        }
    }
    let cursor = project(point(&c.moves[c.index]));
    p.circle_stroke(cursor, radius, Stroke::new(2., GOLD));
    p.circle_filled(cursor, 3., GOLD);
    p.line_segment(
        [zero - Vec2::X * 9., zero + Vec2::X * 9.],
        (1.5, Color32::WHITE),
    );
    p.line_segment(
        [zero - Vec2::Y * 9., zero + Vec2::Y * 9.],
        (1.5, Color32::WHITE),
    );
    let font = FontId::monospace(13.);
    p.text(
        zero + vec2(8., 8.),
        Align2::LEFT_TOP,
        "0,0",
        font.clone(),
        Color32::WHITE,
    );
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
    fn zoom_keeps_the_selected_work_point_under_the_pointer() {
        let mut view = View {
            pan: vec2(20., -10.),
            zoom: 1.,
        };
        let cursor = vec2(120., 90.);
        let work = (cursor - view.pan) / view.zoom;
        for factor in [2., 100., 0.0001] {
            view.zoom_at(cursor, factor);
            assert_eq!(view.pan + work * view.zoom, cursor);
        }
    }
}
