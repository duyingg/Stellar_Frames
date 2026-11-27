use eframe::egui::{self, Color32, Pos2, Rect, Stroke, Vec2};
use reference_explorer::model::*;
use std::f64::consts::{PI, TAU};
#[path = "history_cache.rs"]
mod history_cache;
pub use history_cache::HistoryCache;

#[derive(Clone)]
pub struct Camera {
    pub yaw: f64,
    pub pitch: f64,
    pub zoom: f64,
    pub pan: V3,
    pub target: usize,
    pub perspective: bool,
}
#[derive(Clone, Copy)]
pub struct Projector {
    right: V3,
    up: V3,
    eye: V3,
    pan: V3,
    center: Pos2,
    scale: f64,
    distance: Option<f64>,
}
impl Projector {
    // Target plane keeps the same pixels per AU as the orthographic camera.
    pub fn magnification(self, p: V3) -> Option<f64> {
        let Some(distance) = self.distance else {
            return Some(1.);
        };
        let depth = distance - (p - self.pan).dot(self.eye);
        (depth >= 0.12 * distance).then(|| distance / depth)
    }
    pub fn project(self, p: V3) -> Pos2 {
        let Some(factor) = self.magnification(p) else {
            return Pos2::new(f32::NAN, f32::NAN);
        };
        let q = p - self.pan;
        let scale = self.scale * factor;
        Pos2::new(
            self.center.x + (q.dot(self.right) * scale) as f32,
            self.center.y - (q.dot(self.up) * scale) as f32,
        )
    }
    pub fn visible(self, min: V3, max: V3, offset: V3, rect: Rect) -> bool {
        let mut left = f32::INFINITY;
        let mut top = f32::INFINITY;
        let mut right = f32::NEG_INFINITY;
        let mut bottom = f32::NEG_INFINITY;
        let mut front = 0;
        for x in [min.0, max.0] {
            for y in [min.1, max.1] {
                for z in [min.2, max.2] {
                    let p = self.project(V3(x, y, z) - offset);
                    if !p.x.is_finite() || !p.y.is_finite() {
                        continue;
                    }
                    front += 1;
                    left = left.min(p.x);
                    top = top.min(p.y);
                    right = right.max(p.x);
                    bottom = bottom.max(p.y);
                }
            }
        }
        if front != 8 {
            // A box crossing the near plane must not be rejected based
            // solely on the screen bounds of its surviving corners.
            return front != 0;
        }
        Rect::from_min_max(Pos2::new(left, top), Pos2::new(right, bottom))
            .intersects(rect.expand(3.))
    }
}
impl Camera {
    pub fn projector(&self, r: Rect) -> Projector {
        let (right, up, eye) = self.axes();
        Projector {
            right,
            up,
            eye,
            pan: self.pan,
            center: r.center(),
            scale: self.scale(r),
            distance: self.perspective.then_some(3.5 * self.zoom),
        }
    }
    pub fn new(galaxy: bool) -> Self {
        Self {
            yaw: -0.16,
            pitch: 0.76,
            zoom: if galaxy { 15000. * PC_AU } else { 1.52 },
            pan: V3::default(),
            target: if galaxy { GALAXY } else { 0 },
            perspective: false,
        }
    }
    pub fn axes(&self) -> (V3, V3, V3) {
        let (s, c) = self.yaw.sin_cos();
        let (sp, cp) = self.pitch.sin_cos();
        (
            V3(c, s, 0.),
            V3(-s * sp, c * sp, cp),
            V3(s * cp, -c * cp, sp),
        )
    }
    pub fn scale(&self, r: Rect) -> f64 {
        r.height() as f64 / (2. * self.zoom)
    }
    pub fn project(&self, p: V3, r: Rect) -> Pos2 {
        self.projector(r).project(p)
    }
    pub fn depth(&self, p: V3) -> f64 {
        p.dot(self.axes().2)
    }
    pub fn look_from(&mut self, normal: V3) {
        self.pitch = normal.2.asin();
        self.yaw = if normal.2.abs() == 1. {
            0.
        } else {
            normal.0.atan2(-normal.1)
        };
    }
}

/// The cube's faces and the scene share the same world axes.
pub fn orientation_cube(ui: &mut egui::Ui, camera: &mut Camera) {
    let (area, response) = ui.allocate_exact_size(Vec2::splat(112.), egui::Sense::click_and_drag());
    let painter = ui.painter();
    painter.rect(
        area,
        10.,
        Color32::from_rgb(15, 28, 43),
        Stroke::new(1_f32, Color32::from_rgb(37, 55, 75)),
        egui::StrokeKind::Inside,
    );
    let (right, up, eye) = camera.axes();
    let screen = |vertex: V3| {
        area.center() + Vec2::new(vertex.dot(right) as f32, -vertex.dot(up) as f32) * 28.
    };
    let cursor = response
        .interact_pointer_pos()
        .or_else(|| response.hover_pos());
    let mut chosen = None;
    for (normal, a, b, name) in [
        (V3(1., 0., 0.), V3(0., 1., 0.), V3(0., 0., 1.), "右 +X"),
        (V3(-1., 0., 0.), V3(0., 1., 0.), V3(0., 0., 1.), "左 −X"),
        (V3(0., -1., 0.), V3(1., 0., 0.), V3(0., 0., 1.), "前 −Y"),
        (V3(0., 1., 0.), V3(1., 0., 0.), V3(0., 0., 1.), "后 +Y"),
        (V3(0., 0., 1.), V3(1., 0., 0.), V3(0., 1., 0.), "上 +Z"),
        (V3(0., 0., -1.), V3(1., 0., 0.), V3(0., 1., 0.), "下 −Z"),
    ] {
        let facing = eye.dot(normal);
        if facing <= 0.01 {
            continue;
        }
        let vertices = [
            normal - a - b,
            normal + a - b,
            normal + a + b,
            normal - a + b,
        ]
        .map(screen);
        let hovered = cursor.is_some_and(|cursor| {
            let signs = std::array::from_fn::<_, 4, _>(|i| {
                let edge = vertices[(i + 1) % 4] - vertices[i];
                let v = cursor - vertices[i];
                edge.x * v.y - edge.y * v.x
            });
            signs.iter().all(|s| *s >= 0.) || signs.iter().all(|s| *s <= 0.)
        });
        if hovered {
            chosen = Some(normal);
        }
        let fill = if hovered {
            Color32::from_rgb(30, 91, 99)
        } else {
            let light = (facing * 35.) as u8;
            Color32::from_rgb(31 + light, 52 + light, 72 + light)
        };
        painter.add(egui::Shape::convex_polygon(
            vertices.to_vec(),
            fill,
            Stroke::new(1_f32, Color32::from_rgb(105, 151, 173)),
        ));
        if facing > 0.23 {
            painter.text(
                screen(normal),
                egui::Align2::CENTER_CENTER,
                name,
                egui::FontId::proportional(10.),
                Color32::from_rgb(235, 246, 251),
            );
        }
    }
    // Use the click position even when mouse hover is suppressed on release.
    if response.dragged() {
        let delta = ui.input(|i| i.pointer.delta());
        camera.yaw -= f64::from(delta.x) * 0.012;
        camera.pitch = (camera.pitch + f64::from(delta.y) * 0.012).clamp(-PI / 2., PI / 2.);
    } else if response.clicked() {
        if let Some(normal) = chosen {
            camera.look_from(normal);
        }
    }
    response.on_hover_text("拖动立方体旋转；点击上／下、前／后或左／右的面可对齐世界坐标。");
}
pub fn color(rgb: [u8; 3]) -> Color32 {
    Color32::from_rgb(rgb[0], rgb[1], rgb[2])
}
pub fn alpha(c: Color32, a: u8) -> Color32 {
    Color32::from_rgba_unmultiplied(c.r(), c.g(), c.b(), a)
}

fn clipped(r: Rect, a: Pos2, b: Pos2) -> Option<(Pos2, Pos2)> {
    // Liang-Barsky clipping before converting into the GPU mesh avoids huge offscreen vertices.
    if !a.x.is_finite() || !a.y.is_finite() || !b.x.is_finite() || !b.y.is_finite() {
        return None;
    }
    let d = b - a;
    let mut lo = 0.0f32;
    let mut hi = 1.0f32;
    for (den, num) in [
        (-d.x, a.x - r.left()),
        (d.x, r.right() - a.x),
        (-d.y, a.y - r.top()),
        (d.y, r.bottom() - a.y),
    ] {
        if den.abs() < 1e-20 {
            if num < 0. {
                return None;
            }
        } else {
            let t = num / den;
            if den < 0. {
                lo = lo.max(t);
            } else {
                hi = hi.min(t);
            }
            if lo > hi {
                return None;
            }
        }
    }
    Some((a + d * lo, a + d * hi))
}
pub fn segment(p: &egui::Painter, r: Rect, a: Pos2, b: Pos2, stroke: Stroke) {
    if let Some((a, b)) = clipped(r, a, b) {
        p.line_segment([a, b], stroke);
    }
}
/// Batch stroke segments into GPU meshes instead of independently tessellated
/// egui line shapes. Transparent outer strips retain antialiased thin lines.
#[derive(Default)]
struct StrokeMesh {
    mesh: egui::Mesh,
}
impl StrokeMesh {
    fn line(&mut self, r: Rect, a: Pos2, b: Pos2, width: f32, c: Color32) {
        let Some((a, b)) = clipped(r, a, b) else {
            return;
        };
        let d = b - a;
        if d.length_sq() < 1e-8 {
            return;
        }
        let n = Vec2::new(-d.y, d.x).normalized();
        let inner = n * (width * 0.5);
        let outer = n * (width * 0.5 + 0.6);
        let base = self.mesh.vertices.len() as u32;
        for (pos, col) in [
            (a - outer, Color32::TRANSPARENT),
            (a - inner, c),
            (a + inner, c),
            (a + outer, Color32::TRANSPARENT),
            (b - outer, Color32::TRANSPARENT),
            (b - inner, c),
            (b + inner, c),
            (b + outer, Color32::TRANSPARENT),
        ] {
            self.mesh.colored_vertex(pos, col);
        }
        for i in [0, 4, 1, 1, 4, 5, 1, 5, 2, 2, 5, 6, 2, 6, 3, 3, 6, 7] {
            self.mesh.indices.push(base + i);
        }
    }
    fn paint(self, p: &egui::Painter) {
        if !self.mesh.indices.is_empty() {
            p.add(egui::Shape::mesh(self.mesh));
        }
    }
}
pub fn arrow(p: &egui::Painter, r: Rect, a: Pos2, b: Pos2, c: Color32) {
    segment(p, r, a, b, Stroke::new(1.4_f32, c));
    let d = (b - a).normalized();
    let side = Vec2::new(-d.y, d.x);
    segment(p, r, b, b - d * 7. + side * 3.5, Stroke::new(1.4_f32, c));
    segment(p, r, b, b - d * 7. - side * 3.5, Stroke::new(1.4_f32, c));
}
/// Draw only the current historical interval, with exact current-time endpoints.
/// An undersampled period is shown as samples, never as a fabricated polyline.
pub fn history(
    p: &egui::Painter,
    rect: Rect,
    cam: &Camera,
    track: &reference_explorer::trajectory::Track,
    key: &reference_explorer::trajectory::Key,
    now: f64,
    target: V3,
    selected: bool,
    c: Color32,
    cache: &mut HistoryCache,
) {
    let detail = track.recent.as_ref();
    history_layer(
        p,
        rect,
        cam,
        track,
        key,
        now,
        target,
        selected,
        c,
        cache,
        detail.map(|(window, _)| now - *window),
    );
    if let Some((window, recent)) = detail {
        let detail_key = reference_explorer::trajectory::Key {
            window: *window,
            ..key.clone()
        };
        history_layer(
            p,
            rect,
            cam,
            recent,
            &detail_key,
            now,
            target,
            selected,
            c,
            cache,
            None,
        );
    }
}

fn history_layer(
    p: &egui::Painter,
    rect: Rect,
    cam: &Camera,
    track: &reference_explorer::trajectory::Track,
    key: &reference_explorer::trajectory::Key,
    now: f64,
    target: V3,
    selected: bool,
    c: Color32,
    cache: &mut HistoryCache,
    older_than: Option<f64>,
) {
    let projector = cam.projector(rect);
    let start_time = now - key.window;
    let first = track.evaluator.position(start_time);
    let last = track.evaluator.position(now);
    let range = key.visible_range(now, track.points.len());
    if track.points.len() > 1 && range.is_empty() {
        // The asynchronous cache may be completely outside a short live window.
        // Evaluate this frame's window directly; stale endpoints are insufficient.
        let vertices =
            history_cache::current_gap(track, projector, target, now, key.window, 0., key.window);
        if track.connectable {
            history_cache::draw_partial(
                p,
                rect,
                vertices.into_iter(),
                track.safe_step,
                key.window,
                0.,
                selected,
                c,
            );
        } else {
            let stride = (vertices.len() / 512).max(1);
            let mut cells = std::collections::HashSet::new();
            for (offset, pos) in vertices.into_iter().step_by(stride) {
                if older_than.is_some_and(|limit| start_time + offset >= limit) {
                    continue;
                }
                let cell = ((pos.x / 4.).floor() as i32, (pos.y / 4.).floor() as i32);
                if rect.contains(pos) && cells.insert(cell) {
                    p.circle_filled(
                        pos,
                        if selected { 1.25 } else { 0.9 },
                        alpha(c, if older_than.is_some() { 95 } else { 160 }),
                    );
                }
            }
        }
        let endpoint = projector.project(last - target);
        if older_than.is_none() && rect.contains(endpoint) {
            p.circle_filled(endpoint, 1.8, c);
        }
        return;
    }
    let lo = V3(
        track.bounds_min.0.min(first.0).min(last.0),
        track.bounds_min.1.min(first.1).min(last.1),
        track.bounds_min.2.min(first.2).min(last.2),
    );
    let hi = V3(
        track.bounds_max.0.max(first.0).max(last.0),
        track.bounds_max.1.max(first.1).max(last.1),
        track.bounds_max.2.max(first.2).max(last.2),
    );
    if !projector.visible(lo, hi, target, rect) {
        return;
    }
    if track.points.len() == 1 {
        let pos = projector.project(last - target);
        if rect.contains(pos) {
            p.circle_filled(pos, 2.0, c);
        }
        return;
    }
    let cached = cache.projected(track, cam, rect, target, selected, c);
    if !track.connectable {
        for &index in &cached.cloud {
            if range.contains(&index)
                && older_than.is_none_or(|limit| key.sample_time(index, track.points.len()) < limit)
            {
                p.circle_filled(
                    cached.positions[index],
                    if selected { 1.25 } else { 0.9 },
                    alpha(c, if older_than.is_some() { 95 } else { 160 }),
                );
            }
        }
        let pos = projector.project(last - target);
        if older_than.is_none() && rect.contains(pos) {
            p.circle_filled(pos, 2., c);
        }
        return;
    }
    let step = key.window / (track.points.len() - 1) as f64;
    let shift = key.time - now;
    let point_at = |i: usize| (shift + i as f64 * step, cached.positions[i]);
    let first_offset = point_at(range.start).0;
    let last_offset = point_at(range.end - 1).0;
    let head_gap =
        history_cache::current_gap(track, projector, target, now, key.window, 0., first_offset);
    let tail_gap = history_cache::current_gap(
        track,
        projector,
        target,
        now,
        key.window,
        last_offset,
        key.window,
    );
    let first_chunk = cached
        .chunks
        .iter()
        .position(|chunk| chunk.start >= range.start && chunk.end < range.end);
    let last_chunk = cached
        .chunks
        .iter()
        .rposition(|chunk| chunk.start >= range.start && chunk.end < range.end);
    if let (Some(a), Some(b)) = (first_chunk, last_chunk) {
        let head = head_gap
            .into_iter()
            .chain((range.start + 1..=cached.chunks[a].start).map(point_at));
        history_cache::draw_partial(
            p,
            rect,
            head,
            track.safe_step,
            key.window,
            shift,
            selected,
            c,
        );
        for chunk in &cached.chunks[a..=b] {
            if !chunk.mesh.indices.is_empty() {
                p.add(egui::Shape::Mesh(chunk.mesh.clone()));
            }
        }
        let tail = (cached.chunks[b].end..range.end)
            .map(point_at)
            .chain(tail_gap.into_iter().skip(1));
        history_cache::draw_partial(
            p,
            rect,
            tail,
            track.safe_step,
            key.window,
            shift,
            selected,
            c,
        );
    } else {
        let vertices = head_gap
            .into_iter()
            .chain((range.start + 1..range.end).map(point_at))
            .chain(tail_gap.into_iter().skip(1));
        history_cache::draw_partial(
            p,
            rect,
            vertices,
            track.safe_step,
            key.window,
            shift,
            selected,
            c,
        );
    }
    for fraction in [0.35, 0.70] {
        let t = start_time + key.window * fraction;
        let a = projector.project(track.evaluator.position(t) - target);
        let mut step = (key.window / (track.points.len() - 1) as f64).min(track.safe_step / 4.);
        for _ in 0..6 {
            let b = projector.project(track.evaluator.position((t + step).min(now)) - target);
            if b.distance(a) >= 7. {
                let direction = (b - a).normalized();
                arrow(p, rect, b - direction * 11., b, alpha(c, 190));
                break;
            }
            step = (step * 2.).min(track.safe_step / 2.).min(now - t);
        }
    }
    let endpoint = projector.project(last - target);
    if rect.contains(endpoint) {
        p.circle_filled(endpoint, 1.8, c);
    }
}
pub fn backdrop(p: &egui::Painter, r: Rect) {
    let mut mesh = egui::Mesh::default();
    const CELLS: u32 = 8;
    for y in 0..=CELLS {
        for x in 0..=CELLS {
            let u = x as f32 / CELLS as f32;
            let v = y as f32 / CELLS as f32;
            let glow = (1. - ((u - 0.50).powi(2) * 2.4 + (v - 0.47).powi(2) * 2.2)).clamp(0., 1.);
            mesh.colored_vertex(
                r.min + Vec2::new(u * r.width(), v * r.height()),
                Color32::from_rgb(
                    (11. + 13. * glow) as u8,
                    (20. + 17. * glow) as u8,
                    (33. + 26. * glow) as u8,
                ),
            );
            if x < CELLS && y < CELLS {
                let i = y * (CELLS + 1) + x;
                mesh.indices.extend_from_slice(&[
                    i,
                    i + 1,
                    i + CELLS + 2,
                    i,
                    i + CELLS + 2,
                    i + CELLS + 1,
                ]);
            }
        }
    }
    p.add(egui::Shape::mesh(mesh));
    let hash = |mut x: u32| {
        x ^= x >> 16;
        x = x.wrapping_mul(0x7feb352d);
        x ^= x >> 15;
        x = x.wrapping_mul(0x846ca68b);
        x ^ (x >> 16)
    };
    for k in 0..100u32 {
        let x = hash(k * 2 + 17) as f32 / u32::MAX as f32;
        let y = hash(k * 2 + 9871) as f32 / u32::MAX as f32;
        let c = 32 + (k % 28) as u8;
        p.circle_filled(
            Pos2::new(r.left() + x * r.width(), r.top() + y * r.height()),
            if k % 13 == 0 { 1.2 } else { 0.65 },
            Color32::from_rgb(c, c + 7, c + 18),
        );
    }
}
fn nice(value: f64, up: bool) -> f64 {
    let base = 10f64.powf(value.log10().floor());
    let fraction = value / base;
    let step = if up {
        [1., 2., 5., 10.]
            .into_iter()
            .find(|s| *s >= fraction)
            .unwrap_or(10.)
    } else {
        [10., 5., 2., 1.]
            .into_iter()
            .find(|s| *s <= fraction)
            .unwrap_or(1.)
    };
    base * step
}
pub fn grid(p: &egui::Painter, r: Rect, cam: &Camera, origin: V3, enabled: bool, axes: bool) {
    let step = nice(cam.zoom / 6., true);
    let range = (cam.zoom * 2. / step).ceil().min(14.) as i32;
    if enabled {
        let base_x = (cam.pan.0 - origin.0) / step;
        let base_y = (cam.pan.1 - origin.1) / step;
        let bx = base_x.round() * step;
        let by = base_y.round() * step;
        for k in -range..=range {
            let q = k as f64 * step;
            let a = origin + V3(bx + q, by - range as f64 * step, 0.);
            let b = origin + V3(bx + q, by + range as f64 * step, 0.);
            segment(
                p,
                r,
                cam.project(a, r),
                cam.project(b, r),
                Stroke::new(0.7_f32, Color32::from_rgb(34, 55, 75)),
            );
            let a = origin + V3(bx - range as f64 * step, by + q, 0.);
            let b = origin + V3(bx + range as f64 * step, by + q, 0.);
            segment(
                p,
                r,
                cam.project(a, r),
                cam.project(b, r),
                Stroke::new(0.7_f32, Color32::from_rgb(34, 55, 75)),
            );
        }
        // Dashed guides lie in the reference plane; the optional XYZ overlay
        // below is independent of this visual grid.
        for direction in [V3(1., 0., 0.), V3(0., 1., 0.)] {
            let a = cam.project(origin - direction * (range as f64 * step), r);
            let b = cam.project(origin + direction * (range as f64 * step), r);
            if let Some((a, b)) = clipped(r, a, b) {
                let d = b - a;
                let length = d.length();
                if length > 0. {
                    let unit = d / length;
                    for i in 0..(length / 11.).ceil() as usize {
                        let x = i as f32 * 11.;
                        p.line_segment(
                            [a + unit * x, a + unit * (x + 4.).min(length)],
                            Stroke::new(0.85_f32, Color32::from_rgb(54, 83, 105)),
                        );
                    }
                }
            }
        }
    }
    if axes {
        let a = cam.project(origin, r);
        for (v, c, label) in [
            (V3(1., 0., 0.), Color32::from_rgb(213, 105, 109), "X"),
            (V3(0., 1., 0.), Color32::from_rgb(102, 195, 157), "Y"),
            (V3(0., 0., 1.), Color32::from_rgb(108, 156, 231), "Z"),
        ] {
            let b = cam.project(origin + v * step * 2., r);
            arrow(p, r, a, b, c);
            if r.contains(b) {
                p.text(
                    b + Vec2::new(5., -6.),
                    egui::Align2::LEFT_BOTTOM,
                    label,
                    egui::FontId::proportional(12.),
                    c,
                );
            }
        }
    }
    let x = r.left() + 24.;
    let y = r.bottom() - 48.;
    let raw = 110. / cam.scale(r);
    let unit = if raw < 0.1 {
        1. / AU_KM
    } else if raw >= 1000. * PC_AU {
        1000. * PC_AU
    } else if raw >= PC_AU {
        PC_AU
    } else {
        1.
    };
    let value = nice(raw / unit, false) * unit;
    let width = (value * cam.scale(r)) as f32;
    p.line_segment(
        [Pos2::new(x, y), Pos2::new(x + width, y)],
        Stroke::new(1.5_f32, Color32::from_gray(155)),
    );
    for xx in [x, x + width] {
        p.line_segment(
            [Pos2::new(xx, y - 4.), Pos2::new(xx, y + 4.)],
            Stroke::new(1.0_f32, Color32::from_gray(155)),
        );
    }
    p.text(
        Pos2::new(x, y - 9.),
        egui::Align2::LEFT_BOTTOM,
        {
            let (n, u) = if value < 0.1 {
                (value * AU_KM, "km")
            } else if value >= 1000. * PC_AU {
                (value / (1000. * PC_AU), "千秒差距")
            } else if value >= PC_AU {
                (value / PC_AU, "秒差距")
            } else {
                (value, "AU")
            };
            format!(
                "{} {}",
                format!("{n:.3}")
                    .trim_end_matches('0')
                    .trim_end_matches('.'),
                u
            )
        },
        egui::FontId::proportional(12.),
        Color32::from_gray(166),
    );
}
pub fn origin_label(p: &egui::Painter, canvas: Rect, anchor: Pos2, label: &str) {
    let teal = Color32::from_rgb(128, 230, 218);
    let text = p.layout_no_wrap(label.into(), egui::FontId::proportional(13.), teal);
    let size = text.size() + Vec2::new(16., 8.);
    if canvas.width() < size.x || canvas.height() < size.y {
        return;
    }
    let min = (anchor - Vec2::new(0., size.y / 2.)).clamp(canvas.min, canvas.max - size);
    let rect = Rect::from_min_size(min, size);
    p.rect(
        rect,
        6.,
        Color32::from_rgb(15, 28, 44),
        Stroke::new(1_f32, Color32::from_rgb(46, 67, 88)),
        egui::StrokeKind::Inside,
    );
    p.galley(rect.min + Vec2::new(8., 4.), text, teal);
}
pub fn labels(
    p: &egui::Painter,
    rect: Rect,
    bodies: &[Body],
    objects: &[(usize, Pos2, f32, f64)],
    selected: usize,
    origin: usize,
    merged: bool,
) {
    let mut ordered = objects.to_vec();
    ordered.sort_by_key(|o| {
        if o.0 == selected {
            0
        } else if o.0 == origin {
            1
        } else {
            2
        }
    });
    let mut occupied: Vec<_> = objects
        .iter()
        .map(|o| Rect::from_center_size(o.1, Vec2::splat((o.2 + 4.) * 2.)))
        .collect();
    for (id, pos, radius, _) in ordered {
        let title = if id == 0 && merged {
            "太阳系 · 合并标记"
        } else {
            &bodies[id].name
        };
        let is_origin = id == origin;
        let c = if is_origin {
            Color32::from_rgb(128, 230, 218)
        } else {
            color(bodies[id].color)
        };
        let text = if is_origin {
            format!("{title} · 原点")
        } else {
            title.into()
        };
        let galley = p.layout_no_wrap(text, egui::FontId::proportional(13.), c);
        let padding = Vec2::new(8., 4.);
        let size = galley.size() + padding * 2.;
        let candidates = [
            pos + Vec2::new(radius + if is_origin { 22. } else { 9. }, -size.y * 0.5),
            pos + Vec2::new(radius + 7., -radius - size.y),
            pos + Vec2::new(radius + 7., radius + 3.),
            pos + Vec2::new(-radius - 7. - size.x, -radius - size.y),
            pos + Vec2::new(-radius - 7. - size.x, radius + 3.),
            pos + Vec2::new(-size.x / 2., -radius - size.y - 8.),
            pos + Vec2::new(-size.x / 2., radius + 8.),
        ];
        let mut chosen = None;
        for candidate in candidates {
            let box_rect = Rect::from_min_size(candidate, size);
            if rect.contains_rect(box_rect) && occupied.iter().all(|o| !o.intersects(box_rect)) {
                chosen = Some(box_rect);
                break;
            }
        }
        if chosen.is_none()
            && (id == selected || id == origin)
            && rect.width() >= size.x
            && rect.height() >= size.y
        {
            let pos = candidates[0].clamp(rect.min, rect.max - size);
            chosen = Some(Rect::from_min_size(pos, size));
        }
        if let Some(box_rect) = chosen {
            let nearest = Pos2::new(
                pos.x.clamp(box_rect.left(), box_rect.right()),
                pos.y.clamp(box_rect.top(), box_rect.bottom()),
            );
            if nearest.distance(pos) > radius + 12. {
                let dir = (nearest - pos).normalized();
                segment(
                    p,
                    rect,
                    pos + dir * (radius + 3.),
                    nearest,
                    Stroke::new(0.6_f32, alpha(c, 75)),
                );
            }
            p.rect(
                box_rect,
                6.,
                Color32::from_rgb(15, 28, 44),
                Stroke::new(1_f32, Color32::from_rgb(46, 67, 88)),
                egui::StrokeKind::Inside,
            );
            p.galley(box_rect.min + padding, galley, c);
            occupied.push(box_rect);
        }
    }
}

pub fn galaxy(p: &egui::Painter, r: Rect, cam: &Camera, center: V3, tilted: bool) {
    let basis = |p| if tilted { galactic_to_ecliptic(p) } else { p };
    for arm in 0..4 {
        let mut prev = None;
        for k in 0..200 {
            let rad = (1800. + k as f64 * 67.) * PC_AU;
            let a = (rad / (1800. * PC_AU)).ln() * 2.8 + arm as f64 * PI / 2.;
            let q = cam.project(center + basis(V3(a.cos(), a.sin(), 0.)) * rad, r);
            if let Some(old) = prev {
                segment(
                    p,
                    r,
                    old,
                    q,
                    Stroke::new(4.0_f32, Color32::from_rgb(28, 37, 57)),
                );
            }
            prev = Some(q);
        }
    }
    let c = cam.project(center, r);
    if r.contains(c) {
        p.circle_stroke(
            c,
            7.,
            Stroke::new(1.0_f32, Color32::from_rgb(156, 130, 198)),
        );
        p.text(
            c + Vec2::new(12., -12.),
            egui::Align2::LEFT_CENTER,
            "银河模型中心",
            egui::FontId::proportional(13.),
            Color32::from_rgb(173, 157, 204),
        );
    }
}

/// Mark a fixed world-space center when the camera is following another
/// object and the actual center is outside the visible frustum.
pub fn galactic_center_indicator(p: &egui::Painter, rect: Rect, cam: &Camera, center: V3) {
    let safe = rect.shrink2(Vec2::new(100., 110.));
    if !safe.is_positive() || rect.contains(cam.project(center, rect)) {
        return;
    }
    let (right, up, eye) = cam.axes();
    let q = center - cam.pan;
    let bearing = Vec2::new(q.dot(right) as f32, -q.dot(up) as f32);
    let behind = cam.projector(rect).magnification(center).is_none();
    let direction = if bearing.length() > (q.dot(eye).abs() as f32) * 1e-7 {
        bearing.normalized()
    } else {
        Vec2::new(0., 1.)
    };
    let maxx = if direction.x.abs() > 1e-5 {
        safe.width() * 0.5 / direction.x.abs()
    } else {
        f32::INFINITY
    };
    let maxy = if direction.y.abs() > 1e-5 {
        safe.height() * 0.5 / direction.y.abs()
    } else {
        f32::INFINITY
    };
    let anchor = safe.center() + direction * maxx.min(maxy);
    let label = if behind {
        "银河中心 · 镜头后方"
    } else {
        "银河中心 · 视野外"
    };
    let c = Color32::from_rgb(179, 165, 229);
    let text = p.layout_no_wrap(label.into(), egui::FontId::proportional(12.), c);
    let bubble = Rect::from_center_size(anchor, text.size() + Vec2::new(16., 8.));
    p.rect(
        bubble,
        5.,
        Color32::from_rgb(22, 29, 48),
        Stroke::new(1_f32, Color32::from_rgb(98, 85, 137)),
        egui::StrokeKind::Inside,
    );
    p.galley(bubble.min + Vec2::new(8., 4.), text, c);
    let tip = anchor + direction * (bubble.size().length() * 0.5 + 11.);
    arrow(p, rect, tip - direction * 13., tip, c);
}

pub fn asteroid_belt(
    p: &egui::Painter,
    rect: Rect,
    cam: &Camera,
    sun: V3,
    time: f64,
    labels: bool,
) {
    let scale = cam.scale(rect);
    // The Solar System's AU-scale belt has no visible width on a kpc overview.
    if !(2.0..=5000.).contains(&scale) {
        return;
    }
    let projector = cam.projector(rect);
    let width = V3(3.4, 3.4, 0.25);
    if !projector.visible(sun - width, sun + width, V3::default(), rect) {
        return;
    }
    let rnd = |seed: u32| {
        let mut x = seed.wrapping_mul(747_796_405).wrapping_add(2_891_336_453);
        x = ((x >> ((x >> 28) + 4)) ^ x).wrapping_mul(277_803_737);
        f64::from((x >> 22) ^ x) / f64::from(u32::MAX)
    };
    for i in 0..520u32 {
        let a = 2.1 + 1.2 * rnd(i * 4 + 1);
        let phase = TAU * ((time / (YEAR * a.powf(1.5))).rem_euclid(1.) + rnd(i * 4 + 2));
        let (sin, cos) = phase.sin_cos();
        let z = (rnd(i * 4 + 3) - 0.5) * 0.42 * sin;
        let pos = projector.project(sun + V3(a * cos, a * sin, z));
        if rect.contains(pos) {
            p.circle_filled(
                pos,
                if i % 13 == 0 { 1.0 } else { 0.63 },
                Color32::from_rgba_unmultiplied(176, 159, 132, if i % 13 == 0 { 123 } else { 76 }),
            );
        }
    }
    if labels && scale >= 25. {
        let pos = projector.project(sun + V3(2.60, 0., 0.));
        if rect.shrink(48.).contains(pos) {
            p.text(
                pos,
                egui::Align2::CENTER_BOTTOM,
                "主小行星带 · 示意",
                egui::FontId::proportional(11.),
                Color32::from_rgb(179, 165, 148),
            );
        }
    }
}

pub fn sphere(
    p: &egui::Painter,
    c: Pos2,
    r: f32,
    body: &Body,
    time: f64,
    cam: &Camera,
    texture: Option<egui::TextureId>,
) {
    if body.name == "太阳" || body.kind == "教学示意对象" {
        for k in (1..=3).rev() {
            p.circle_filled(c, r + k as f32 * 3., alpha(color(body.color), 12));
        }
    }
    // Triangulated sphere with Lambert lighting and rotating surface bands/meridians.
    let (right, up, eye) = cam.axes();
    let spin = spin_angle(body, time);
    let (st, ct) = body.tilt.sin_cos();
    let vertex = |lat: f64, lon: f64| {
        let (s, co) = (lon + spin).sin_cos();
        let n = V3(lat.cos() * co, lat.cos() * s, lat.sin());
        let n = V3(n.0, n.1 * ct - n.2 * st, n.1 * st + n.2 * ct);
        (
            Pos2::new(c.x + r * n.dot(right) as f32, c.y - r * n.dot(up) as f32),
            n,
        )
    };
    let light = V3(-0.5, -0.7, 1.).unit();
    let mut mesh = texture.map_or_else(egui::Mesh::default, egui::Mesh::with_texture);
    // Geometry follows the on-screen radius; texture resolution stays at 2K.
    // Tiny planets cannot display the extra triangles of a large preview mesh.
    let lat_n = if r > 50. { 24 } else { 12 };
    let lon_n = lat_n * 2;
    for a in 0..lat_n {
        for b in 0..lon_n {
            let lat = -PI / 2. + PI * a as f64 / lat_n as f64;
            let lon = TAU * b as f64 / lon_n as f64;
            let corners = [
                vertex(lat, lon),
                vertex(lat + PI / lat_n as f64, lon),
                vertex(lat + PI / lat_n as f64, lon + TAU / lon_n as f64),
                vertex(lat, lon + TAU / lon_n as f64),
            ];
            let normal = (corners[0].1 + corners[1].1 + corners[2].1 + corners[3].1) * 0.25;
            if normal.dot(eye) < -0.08 {
                continue;
            }
            let start = mesh.vertices.len() as u32;
            for (j, (pos, n)) in corners.into_iter().enumerate() {
                let bright = if body.name == "太阳" {
                    1.
                } else {
                    0.34 + 0.66 * n.dot(light).max(0.)
                };
                let rgb = if texture.is_some() {
                    [255, 255, 255]
                } else {
                    body.color
                };
                let col = Color32::from_rgb(
                    (rgb[0] as f64 * bright) as u8,
                    (rgb[1] as f64 * bright) as u8,
                    (rgb[2] as f64 * bright) as u8,
                );
                let u = (b + usize::from(j >= 2)) as f32 / lon_n as f32;
                let v = 1. - (a + usize::from(j == 1 || j == 2)) as f32 / lat_n as f32;
                mesh.vertices.push(egui::epaint::Vertex {
                    pos,
                    uv: if texture.is_some() {
                        Pos2::new(u, v)
                    } else {
                        egui::epaint::WHITE_UV
                    },
                    color: col,
                });
            }
            mesh.indices.extend_from_slice(&[
                start,
                start + 1,
                start + 2,
                start,
                start + 2,
                start + 3,
            ]);
        }
    }
    p.add(egui::Shape::mesh(mesh));
    p.circle_stroke(c, r, Stroke::new(0.7_f32, alpha(color(body.color), 100)));
    if body.name == "土星" {
        let mut last = None;
        for k in 0..=60 {
            let a = k as f32 / 60. * std::f32::consts::TAU;
            let pt = c + Vec2::new(a.cos() * r * 1.8, a.sin() * r * 0.42);
            if let Some(old) = last {
                p.line_segment(
                    [old, pt],
                    Stroke::new(2.0_f32, alpha(color(body.color), 130)),
                );
            }
            last = Some(pt);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn perspective_projects_depth_and_skips_points_behind_the_camera() {
        let rect = Rect::from_min_size(Pos2::ZERO, Vec2::new(800., 600.));
        let mut cam = Camera::new(false);
        let (right, _, eye) = cam.axes();
        let base = right * 0.5;
        let close = base + eye * cam.zoom;
        let far = base - eye * cam.zoom;
        let ortho = cam.projector(rect);
        assert_eq!(ortho.project(close), ortho.project(far));
        cam.perspective = true;
        let perspective = cam.projector(rect);
        assert_eq!(perspective.project(base), ortho.project(base));
        assert!(perspective.project(close).x > perspective.project(base).x);
        assert!(perspective.project(base).x > perspective.project(far).x);
        let hidden = base + eye * (4. * cam.zoom);
        assert!(!perspective.project(hidden).x.is_finite());
        assert!(clipped(
            rect,
            perspective.project(close),
            perspective.project(hidden)
        )
        .is_none());
    }
    #[test]
    fn missing_intervals_are_resampled_instead_of_skipped_or_bridged() {
        use reference_explorer::trajectory::*;
        let bodies = demo_bodies();
        let key = Key {
            origin: 3,
            spatial: false,
            time: 0.,
            window: 30.,
            objects: vec![9],
            budget: 8192,
            tolerance: 0.,
        };
        let track = sample(&bodies, &key, 9, 8192);
        let cam = Camera::new(false);
        let rect = Rect::from_min_size(Pos2::ZERO, Vec2::new(800., 600.));
        let projector = cam.projector(rect);
        for (now, from, to) in [
            (300., 0., 30.),
            (-300., 0., 30.),
            (10., 20., 30.),
            (-10., 0., 10.),
        ] {
            let vertices =
                history_cache::current_gap(&track, projector, V3::default(), now, 30., from, to);
            assert!(vertices.len() > 2);
            assert_eq!(vertices.first().unwrap().0, from);
            assert_eq!(vertices.last().unwrap().0, to);
            for pair in vertices.windows(2) {
                assert!(pair[1].0 - pair[0].0 <= track.safe_step * (1. + 1e-10));
            }
            for (offset, pos) in vertices {
                assert!(offset >= 0. && offset <= 30.);
                let expected = projector.project(relative(&bodies, 9, 3, now - 30. + offset).p);
                assert!(pos.distance(expected) < 0.001);
            }
        }
    }
    #[test]
    fn expired_cache_still_draws_a_short_current_tail() {
        use reference_explorer::trajectory::*;
        let bodies = demo_bodies();
        let key = Key {
            origin: 0,
            spatial: false,
            time: 0.,
            window: 90.,
            objects: vec![3],
            budget: 8192,
            tolerance: 0.,
        };
        let track = sample(&bodies, &key, 3, 8192);
        let ctx = egui::Context::default();
        let mut cam = Camera::new(false);
        cam.zoom = 0.5;
        let now = 200.; // Cache [-90,0] is outside the current [110,200] window.
        let target = relative(&bodies, 3, 0, now).p;
        let mut cache = HistoryCache::default();
        let output = ctx.run(egui::RawInput::default(), |ctx| {
            let p = ctx.layer_painter(egui::LayerId::background());
            history(
                &p,
                Rect::from_min_size(Pos2::ZERO, Vec2::new(800., 600.)),
                &cam,
                &track,
                &key,
                now,
                target,
                true,
                Color32::WHITE,
                &mut cache,
            );
        });
        assert!(
            output
                .shapes
                .iter()
                .any(|s| matches!(&s.shape, egui::Shape::Mesh(m) if !m.indices.is_empty())),
            "a stale cache must not reduce the live tail to a dot"
        );
    }
    #[test]
    fn projected_history_reuses_meshes_and_invalidates_camera_changes() {
        use reference_explorer::trajectory::{sample, Key};
        let b = demo_bodies();
        let key = Key {
            origin: 3,
            spatial: false,
            time: 100.,
            window: 5. * YEAR,
            objects: vec![4],
            budget: 8192,
            tolerance: 0.,
        };
        let track = sample(&b, &key, 4, 8192);
        let mut camera = Camera::new(false);
        let rect = Rect::from_min_size(Pos2::ZERO, Vec2::new(1200., 800.));
        let mut cache = HistoryCache::default();
        let first = cache
            .projected(&track, &camera, rect, V3::default(), true, Color32::WHITE)
            .chunks[0]
            .mesh
            .clone();
        let same = cache
            .projected(&track, &camera, rect, V3::default(), true, Color32::WHITE)
            .chunks[0]
            .mesh
            .clone();
        assert!(std::sync::Arc::ptr_eq(&first, &same));
        camera.yaw += 0.1;
        let changed = cache
            .projected(&track, &camera, rect, V3::default(), true, Color32::WHITE)
            .chunks[0]
            .mesh
            .clone();
        assert!(!std::sync::Arc::ptr_eq(&first, &changed));
    }
    #[test]
    fn reused_mesh_chunks_never_cross_current_time_window_boundaries() {
        use reference_explorer::trajectory::{sample, Key};
        let b = demo_bodies();
        let key = Key {
            origin: 3,
            spatial: false,
            time: 100.,
            window: 5. * YEAR,
            objects: vec![4],
            budget: 8192,
            tolerance: 0.,
        };
        let track = sample(&b, &key, 4, 8192);
        let camera = Camera::new(false);
        let rect = Rect::from_min_size(Pos2::ZERO, Vec2::new(1200., 800.));
        let mut cache = HistoryCache::default();
        let cached = cache.projected(&track, &camera, rect, V3::default(), true, Color32::WHITE);
        for now in [-100., 100., 300.] {
            let range = key.visible_range(now, track.points.len());
            for chunk in cached
                .chunks
                .iter()
                .filter(|chunk| chunk.start >= range.start && chunk.end < range.end)
            {
                assert!(key.sample_time(chunk.start, track.points.len()) > now - key.window);
                assert!(key.sample_time(chunk.end, track.points.len()) < now);
            }
        }
    }
    #[test]
    fn batched_strokes_remain_clipped_and_have_valid_indices() {
        let rect = Rect::from_min_size(Pos2::new(100., 100.), Vec2::new(800., 600.));
        let mut strokes = StrokeMesh::default();
        for (a, b) in [
            (Pos2::new(-10000., 300.), Pos2::new(20000., 300.)),
            (Pos2::new(200., -4000.), Pos2::new(200., 5000.)),
            (Pos2::new(300., 300.), Pos2::new(300., 300.)),
        ] {
            strokes.line(rect, a, b, 1.7, Color32::WHITE);
        }
        assert!(!strokes.mesh.vertices.is_empty());
        assert!(strokes
            .mesh
            .indices
            .iter()
            .all(|i| (*i as usize) < strokes.mesh.vertices.len()));
        assert!(strokes
            .mesh
            .vertices
            .iter()
            .all(|v| rect.expand(2.).contains(v.pos)));
    }
    #[test]
    fn camera_projection_is_linear_and_basis_orthogonal() {
        let c = Camera::new(false);
        let (r, u, e) = c.axes();
        assert!(r.dot(u).abs() < 1e-14);
        assert!(r.dot(e).abs() < 1e-14);
        assert!(u.dot(e).abs() < 1e-14);
        let rect = Rect::from_min_size(Pos2::ZERO, Vec2::new(1200., 800.));
        let a = c.project(V3(1., 2., 3.), rect);
        let b = c.project(V3(2., 4., 6.), rect);
        assert!((b - rect.center() - (a - rect.center()) * 2.).length() < 0.001);
    }
    #[test]
    fn dense_trajectory_projection_error_below_one_pixel_in_standard_views() {
        use reference_explorer::trajectory::{sample, Key};
        let bodies = demo_bodies();
        let rect = Rect::from_min_size(Pos2::ZERO, Vec2::new(1400., 900.));
        for (origin, id, window, zoom, galaxy) in [
            (3, 4, 5. * YEAR, 3.2, false),
            (3, 1, 5. * YEAR, 3.2, false),
            (3, 9, 30., 0.008, false),
            (9, 3, 30., 0.008, false),
            (GALAXY, 0, 1e8 * YEAR, 15000. * PC_AU, true),
            (0, 16, 1e8 * YEAR, 15000. * PC_AU, true),
        ] {
            let key = Key {
                origin,
                spatial: false,
                time: 125.,
                window,
                objects: vec![id],
                budget: 8192,
                tolerance: 0.,
            };
            let track = sample(&bodies, &key, id, 8192);
            assert!(!track.limited);
            let mut cam = Camera::new(galaxy);
            cam.zoom = zoom;
            let mut worst = 0.0f32;
            for i in 0..track.points.len() - 1 {
                let a = cam.project(track.points[i], rect);
                let b = cam.project(track.points[i + 1], rect);
                let ab = b - a;
                for sub in 1..16 {
                    let t = key.time - key.window
                        + key.window * (i as f64 + sub as f64 / 16.)
                            / (track.points.len() - 1) as f64;
                    let dense = cam.project(relative(&bodies, id, origin, t).p, rect);
                    let h = if ab.length_sq() > 0. {
                        ((dense - a).dot(ab) / ab.length_sq()).clamp(0., 1.)
                    } else {
                        0.
                    };
                    worst = worst.max(dense.distance(a + ab * h));
                }
            }
            assert!(worst < 1., "origin={origin} id={id}: {worst} px");
        }
    }
}
