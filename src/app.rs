use crate::view::{self, Camera};
use eframe::egui::{self, Color32, RichText, Stroke, Vec2};
use reference_explorer::{model::*, trajectory::*};
use std::{
    collections::VecDeque,
    sync::Arc,
    time::{Duration, Instant},
};

#[path = "panels.rs"]
mod panels;

const BASE: Color32 = Color32::from_rgb(11, 20, 33);
const PANEL: Color32 = Color32::from_rgb(16, 26, 40);
const CARD: Color32 = Color32::from_rgb(18, 31, 47);
const CONTROL: Color32 = Color32::from_rgb(22, 39, 56);
const EDGE: Color32 = Color32::from_rgb(37, 55, 75);
const INK: Color32 = Color32::from_rgb(239, 247, 255);
const TEAL: Color32 = Color32::from_rgb(128, 230, 218);
const MUTED: Color32 = Color32::from_rgb(154, 174, 195);
const WARNING: Color32 = Color32::from_rgb(244, 198, 137);
const MAX_HISTORY: f64 = 1e9 * YEAR;
fn history_slider_baseline(galaxy: bool) -> f64 {
    if galaxy {
        1e8 * YEAR
    } else {
        10. * YEAR
    }
}

fn history_slider_end(window: f64, maximum: f64) -> (f64, f64) {
    if window >= maximum && maximum < MAX_HISTORY {
        (maximum, (maximum * 10.).min(MAX_HISTORY))
    } else {
        (window, maximum)
    }
}
#[derive(Clone)]
struct Scene {
    time: f64,
    speed: f64,
    playing: bool,
    direction: f64,
    window: f64,
    origin: usize,
    selected: usize,
    cam: Camera,
    trails: Vec<bool>,
    live: bool,
    history_window: f64,
    tail_window: f64,
    slider_max: f64,
    slider_latched: bool,
    galactic_tracks: bool,
}
impl Scene {
    fn new(galaxy: bool, n: usize) -> Self {
        let mut trails = vec![false; n];
        if galaxy {
            for i in [0, 16, 17, 18, 19] {
                trails[i] = true;
            }
        } else {
            for i in [0, 1, 2, 3, 4] {
                trails[i] = true;
            }
        }
        Self {
            time: 0.,
            speed: if galaxy { 1e6 * YEAR } else { 30. },
            playing: false,
            direction: 1.,
            window: if galaxy { 1e8 * YEAR } else { 5. * YEAR },
            origin: if galaxy { GALAXY } else { 0 },
            selected: if galaxy { 0 } else { 3 },
            cam: Camera::new(galaxy),
            trails,
            live: false,
            history_window: if galaxy { 1e8 * YEAR } else { 5. * YEAR },
            tail_window: if galaxy { 1e7 * YEAR } else { 90. },
            slider_max: history_slider_baseline(galaxy),
            slider_latched: false,
            galactic_tracks: true,
        }
    }
    fn spatial(&self) -> bool {
        self.cam.perspective && self.galactic_tracks
    }
}
pub struct Explorer {
    app_icon: egui::TextureHandle,
    bodies: Arc<Vec<Body>>,
    scenes: Vec<Scene>,
    scene: usize,
    worker: Worker,
    batch: Option<Batch>,
    generation: u64,
    requested: Option<Key>,
    busy: bool,
    last_request: Instant,
    last_tick: Instant,
    search: String,
    show_grid: bool,
    show_axes: bool,
    show_origin: bool,
    show_labels: bool,
    show_asteroids: bool,
    show_velocity: bool,
    show_tracks: bool,
    velocity_scale: f64,
    budget: usize,
    guide: Option<usize>,
    help: bool,
    fps: VecDeque<f64>,
    benchmark: Option<crate::benchmark::Run>,
    switch_start: Option<Instant>,
    last_latency: f64,
    screenshot: Option<std::path::PathBuf>,
    screenshot_size: [f32; 2],
    screenshot_popup: Option<&'static str>,
    screenshot_requested: bool,
    started: Instant,
    viewport_sized: bool,
    viewport_pixels: f64,
    inspector_tab: usize,
    show_catalog: bool,
    show_inspector: bool,
    compact: bool,
    compact_catalog: bool,
    compact_inspector: bool,
    ui_scale: f32,
    ui_initialized: bool,
    canvas_rect: egui::Rect,
    guide_rect: Option<egui::Rect>,
    footer_height: f32,
    history_cache: view::HistoryCache,
    textures: crate::textures::PlanetTextures,
    mode_rects: [egui::Rect; 2],
}
impl Explorer {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let mut app = Self::create(&cc.egui_ctx);
        if app.screenshot.is_some() || std::env::args().any(|a| a == "--benchmark") {
            cc.egui_ctx.set_pixels_per_point(1.0);
        }
        if std::env::args().any(|a| a == "--benchmark") {
            app.benchmark = Some(crate::benchmark::Run::new(cc));
        }
        app
    }
    fn create(ctx: &egui::Context) -> Self {
        ctx.set_theme(egui::Theme::Dark);
        ctx.set_visuals(egui::Visuals::dark());
        let mut fonts = egui::FontDefinitions::default();
        let windows = std::env::var_os("WINDIR")
            .map(std::path::PathBuf::from)
            .unwrap_or_else(|| "C:/Windows".into());
        let chinese_fonts = if cfg!(target_os = "macos") {
            [
                "/System/Library/Fonts/PingFang.ttc",
                "/System/Library/Fonts/STHeiti Medium.ttc",
                "/System/Library/Fonts/Supplemental/Songti.ttc",
                "/System/Library/Fonts/Supplemental/Arial Unicode.ttf",
            ].into_iter().map(std::path::PathBuf::from).collect::<Vec<_>>()
        } else {
            ["msyh.ttc", "simhei.ttf"].into_iter()
                .map(|font| windows.join("Fonts").join(font)).collect()
        };
        for path in chinese_fonts {
            if let Ok(data) = std::fs::read(path) {
                fonts
                    .font_data
                    .insert("chinese".into(), egui::FontData::from_owned(data).into());
                fonts
                    .families
                    .get_mut(&egui::FontFamily::Proportional)
                    .unwrap()
                    .insert(0, "chinese".into());
                fonts
                    .families
                    .get_mut(&egui::FontFamily::Monospace)
                    .unwrap()
                    .push("chinese".into());
                break;
            }
        }
        let number_family = egui::FontFamily::Name("numbers".into());
        let mut number_fonts = fonts.families[&egui::FontFamily::Proportional].clone();
        if let Ok(data) = std::fs::read(windows.join("Fonts").join("bahnschrift.ttf")) {
            fonts
                .font_data
                .insert("numbers".into(), egui::FontData::from_owned(data).into());
            number_fonts.insert(0, "numbers".into());
        }
        fonts.families.insert(number_family, number_fonts);
        ctx.set_fonts(fonts);
        let mut style = (*ctx.style()).clone();
        style.spacing.item_spacing = Vec2::new(8., 6.);
        style.spacing.button_padding = Vec2::new(10., 6.);
        style.spacing.interact_size = Vec2::new(38., 34.);
        style.visuals.panel_fill = PANEL;
        style.visuals.window_fill = CARD;
        style.visuals.window_stroke = Stroke::new(1_f32, EDGE);
        style.visuals.extreme_bg_color = CONTROL;
        style.visuals.override_text_color = None;
        style.visuals.selection.bg_fill = Color32::from_rgb(23, 52, 62);
        style.visuals.selection.stroke = Stroke::new(1_f32, TEAL);
        let widgets = &mut style.visuals.widgets;
        for (widget, fill, border, fg) in [
            (&mut widgets.noninteractive, PANEL, EDGE, INK),
            (&mut widgets.inactive, CONTROL, EDGE, MUTED),
            (
                &mut widgets.hovered,
                Color32::from_rgb(26, 53, 70),
                TEAL,
                INK,
            ),
            (
                &mut widgets.active,
                Color32::from_rgb(36, 70, 81),
                TEAL,
                INK,
            ),
            (&mut widgets.open, Color32::from_rgb(24, 48, 64), EDGE, INK),
        ] {
            widget.bg_fill = fill;
            widget.weak_bg_fill = fill;
            widget.bg_stroke = Stroke::new(1_f32, border);
            widget.fg_stroke = Stroke::new(1_f32, fg);
            widget.corner_radius = egui::CornerRadius::same(8);
            widget.expansion = 0.;
        }
        ctx.set_style(style);
        let benchmark = std::env::args().any(|a| a == "--benchmark");
        let mut bodies = demo_bodies();
        if benchmark {
            crate::benchmark::add_fixture(&mut bodies);
        }
        let bodies = Arc::new(bodies);
        let worker = Worker::new(bodies.clone());
        let mut scenes = vec![
            Scene::new(false, bodies.len()),
            Scene::new(true, bodies.len()),
        ];
        if benchmark {
            scenes[0].trails.fill(true);
            scenes[0].window = 20. * YEAR;
            scenes[0].playing = true;
            scenes[0].cam.zoom = 40.;
            scenes[0].origin = 9;
            scenes[0].cam.target = 9;
        }
        let icon = crate::branding::icon(64);
        let app_icon = ctx.load_texture(
            "stellar-frames-icon",
            egui::ColorImage::from_rgba_unmultiplied(
                [icon.width as usize, icon.height as usize],
                &icon.rgba,
            ),
            egui::TextureOptions::LINEAR,
        );
        let mut app = Self {
            app_icon,
            bodies,
            scenes,
            scene: 0,
            worker,
            batch: None,
            generation: 0,
            requested: None,
            busy: false,
            last_request: Instant::now() - Duration::from_secs(1),
            last_tick: Instant::now(),
            search: String::new(),
            show_grid: true,
            show_axes: false,
            show_origin: true,
            show_labels: true,
            show_asteroids: true,
            show_velocity: false,
            show_tracks: true,
            velocity_scale: 1.,
            budget: if benchmark { 8192 } else { 16384 },
            guide: None,
            help: false,
            fps: VecDeque::new(),
            benchmark: None,
            switch_start: None,
            last_latency: 0.,
            screenshot: std::env::args().find_map(|a| {
                a.strip_prefix("--screenshot=")
                    .map(std::path::PathBuf::from)
            }),
            screenshot_requested: false,
            screenshot_size: [1920., 1080.],
            screenshot_popup: None,
            started: Instant::now(),
            viewport_sized: false,
            viewport_pixels: 720.,
            inspector_tab: 0,
            show_catalog: true,
            show_inspector: true,
            compact: false,
            compact_catalog: false,
            compact_inspector: false,
            ui_scale: 1.0,
            ui_initialized: false,
            canvas_rect: egui::Rect::NOTHING,
            guide_rect: None,
            footer_height: 0.,
            history_cache: view::HistoryCache::default(),
            textures: crate::textures::PlanetTextures::default(),
            mode_rects: [egui::Rect::NOTHING; 2],
        };
        if let Some(i) = std::env::args().find_map(|a| {
            a.strip_prefix("--preview=")
                .and_then(|s| s.parse::<usize>().ok())
        }) {
            app.guide(i.min(2));
        }
        if let Some(case) =
            std::env::args().find_map(|a| a.strip_prefix("--case=").map(str::to_owned))
        {
            match case.as_str() {
                "scene-menu" => app.screenshot_popup = Some("scene"),
                "3d-details" => {
                    app.sm().cam.perspective = true;
                    app.sm().time = 74.;
                    app.sm().window = 25.;
                    app.sm().cam.zoom = 2.6;
                }
                "galaxy-3d" => {
                    app.guide(2);
                    app.sm().cam.perspective = true;
                    app.sm().cam.yaw = 0.6;
                }
                "galaxy-follow-center" => {
                    app.guide(2);
                    app.guide = None;
                    app.focus(0);
                    app.sm().cam.perspective = true;
                    app.sm().cam.zoom = 3500. * PC_AU;
                    app.sm().cam.yaw = 0.6;
                    app.sm().time = 50e6 * YEAR;
                }
                "asteroid-belt" => {
                    app.sm().cam.zoom = 4.5;
                    app.sm().time = 90.;
                }
                "halley" => {
                    let id = app.bodies.iter().position(|b| b.name == "哈雷彗星").unwrap();
                    let orbit = app.bodies[id].orbit;
                    let s = app.sm();
                    s.trails.fill(false);
                    s.trails[id] = true;
                    s.selected = id;
                    s.window = orbit.period;
                    s.history_window = s.window;
                    s.cam.perspective = true;
                    s.galactic_tracks = false;
                    let perihelion = -orbit.phase * orbit.period / std::f64::consts::TAU;
                    let near = orbit.state(perihelion).p;
                    let far = orbit.state(perihelion + orbit.period / 2.).p;
                    s.cam.pan = (near + far) * 0.5;
                    s.cam.zoom = 20.;
                }
                "outer-history" => {
                    app.sm().trails.fill(false);
                    app.sm().trails[7] = true;
                    app.sm().trails[8] = true;
                    app.sm().selected = 8;
                    app.sm().window = 165. * YEAR;
                    app.sm().cam.zoom = 40.;
                }
                "small-window" | "reference-menu" => {
                    app.set_origin(3);
                    app.sm().selected = 4;
                    app.sm().time = 710.;
                    app.sm().window = 4. * YEAR;
                    app.sm().cam.zoom = 2.55;
                    app.sm().trails.fill(false);
                    app.sm().trails[0] = true;
                    app.sm().trails[4] = true;
                    if case == "small-window" {
                        app.screenshot_size = [1060., 700.];
                    } else {
                        app.screenshot_popup = Some("reference");
                    }
                }
                "display-time" => {
                    app.guide(1);
                    app.guide = None;
                    app.start_live();
                    app.sm().window = 7.;
                    app.sm().time = 22.;
                    app.sm().speed = 1.;
                    app.sm().cam.zoom = 0.0042;
                    app.inspector_tab = 2;
                }
                "short-tail-fast" => {
                    app.guide(1);
                    app.guide = None;
                    app.start_live();
                    app.sm().window = 7.;
                    app.sm().speed = YEAR;
                    app.inspector_tab = 1;
                }
                "mode-roundtrip" => {
                    app.set_origin(3);
                    app.sm().selected = 4;
                    app.sm().time = 2. * YEAR;
                    app.start_live();
                    app.sm().window = 7.;
                    app.start_full();
                    app.sm().playing = false;
                    app.inspector_tab = 1;
                }
                "full-outer-orbits" => {
                    app.sm().trails.fill(false);
                    for i in 1..=8 {
                        app.sm().trails[i] = true;
                    }
                    app.sm().cam.zoom = 40.;
                    app.sm().window = 165. * YEAR;
                }
                "earth-mars" => {
                    app.guide(0);
                    app.set_origin(3);
                    app.sm().selected = 4;
                    app.sm().time = 2. * YEAR;
                }
                "moon-frame" => {
                    app.guide(1);
                    app.set_origin(9);
                    app.sm().selected = 3;
                    app.sm().time = 120.;
                }
                "galaxy-earth" => {
                    app.guide(2);
                    app.set_origin(3);
                    app.sm().selected = 3;
                    app.sm().time = 2e6 * YEAR;
                }
                "live-tail" => {
                    app.sm().live = true;
                    app.sm().window = 90.;
                    app.sm().playing = true;
                }
                "planet-detail" => {
                    app.sm().selected = 3;
                    app.near_selected();
                }
                "sampling-limit" => {
                    app.guide(1);
                    app.start_live();
                    app.sm().playing = false;
                    app.sm().window = 1e8 * YEAR;
                    app.inspector_tab = 1;
                }
                _ => {}
            }
        }
        app
    }
    fn s(&self) -> &Scene {
        &self.scenes[self.scene]
    }
    fn sm(&mut self) -> &mut Scene {
        &mut self.scenes[self.scene]
    }
    fn start_live(&mut self) {
        if self.s().live {
            return;
        }
        let s = self.sm();
        s.history_window = s.window;
        s.window = s.tail_window;
        s.live = true;
        s.playing = true;
        self.show_tracks = true;
        self.request_history(self.trajectory_key());
    }
    fn start_full(&mut self) {
        if !self.s().live {
            return;
        }
        let s = self.sm();
        s.tail_window = s.window;
        s.window = s.history_window;
        s.live = false;
        self.show_tracks = true;
        self.request_history(self.trajectory_key());
    }
    fn set_origin(&mut self, id: usize) {
        let s = self.sm();
        s.origin = id;
        s.cam.target = id;
        s.cam.pan = V3::default();
        self.switch_start = Some(Instant::now());
        self.invalidate();
    }
    fn invalidate(&mut self) {
        self.generation = self.worker.cancel();
        self.requested = None;
        self.batch = None;
        self.busy = false;
    }
    fn seek(&mut self, time: f64) {
        if !time.is_finite() {
            return;
        }
        let limit = if self.scene == 1 {
            1e9 * YEAR
        } else {
            10000. * YEAR
        };
        self.sm().time = time.clamp(-limit, limit);
        self.sm().playing = false;
        self.invalidate();
    }
    fn focus(&mut self, id: usize) {
        self.sm().cam.target = id;
        self.sm().cam.pan = V3::default();
    }
    fn focus_galactic_center(&mut self) {
        self.focus(GALAXY);
        self.sm().cam.zoom = 15_000. * PC_AU;
    }
    fn reset_camera(&mut self) {
        let perspective = self.s().cam.perspective;
        let mut cam = Camera::new(self.scene == 1);
        cam.perspective = perspective;
        self.sm().cam = cam;
    }
    fn near_selected(&mut self) {
        let id = self.s().selected;
        self.focus(id);
        let zoom = if id == GALAXY {
            15000. * PC_AU
        } else if id == 0 {
            3.2
        } else if self.bodies[id].kind == "卫星" {
            self.bodies[id].orbit.a * 3.
        } else if let Some(child) = self.bodies.iter().find(|b| b.parent == Some(id)) {
            child.orbit.a * 3.
        } else if self.bodies[id].kind == "教学示意对象" {
            2000. * PC_AU
        } else {
            self.bodies[id].orbit.a * 1.5
        };
        self.sm().cam.zoom = zoom;
    }
    fn switch_scene(&mut self, id: usize) {
        if self.scene != id {
            self.guide = None;
            self.scene = id;
            self.invalidate();
            self.search.clear();
        }
    }
    fn guide(&mut self, id: usize) {
        self.switch_scene(if id == 2 { 1 } else { 0 });
        self.guide = Some(id);
        let s = self.sm();
        let perspective = s.cam.perspective;
        if s.live {
            s.tail_window = s.window;
        }
        s.live = false;
        s.playing = false;
        s.time = 0.;
        s.direction = 1.;
        match id {
            0 => {
                s.origin = 0;
                s.selected = 3;
                s.cam = Camera::new(false);
                s.window = 5. * YEAR;
                s.speed = 30.;
                s.trails.fill(false);
                for i in [0, 3, 4] {
                    s.trails[i] = true;
                }
            }
            1 => {
                s.origin = 3;
                s.selected = 9;
                s.cam = Camera::new(false);
                s.cam.target = 3;
                s.cam.zoom = 0.008;
                s.window = 30.;
                s.speed = 1.;
                s.trails.fill(false);
                for i in [3, 9] {
                    s.trails[i] = true;
                }
            }
            _ => {
                s.origin = GALAXY;
                s.selected = 0;
                s.cam = Camera::new(true);
                s.window = 1e8 * YEAR;
                s.speed = 1e6 * YEAR;
                s.trails.fill(false);
                for i in [0, 16, 17, 18, 19] {
                    s.trails[i] = true;
                }
            }
        }
        s.cam.perspective = perspective;
        s.history_window = s.window;
        self.show_tracks = true;
        self.invalidate();
    }
    fn trajectory_key(&self) -> Key {
        Key {
            origin: if self.s().spatial() {
                self.s().cam.target
            } else {
                self.s().origin
            },
            spatial: self.s().spatial(),
            time: self.s().time,
            window: self.s().window,
            objects: if self.show_tracks && self.s().window > 0. {
                self.s()
                    .trails
                    .iter()
                    .enumerate()
                    .filter_map(|(i, &v)| v.then_some(i))
                    .collect()
            } else {
                vec![]
            },
            budget: self.budget,
            tolerance: if self.benchmark.is_some() {
                0.
            } else {
                0.2 * self.s().cam.zoom * 2. / self.viewport_pixels.max(200.)
            },
        }
    }
    fn position_in_view(&self, id: usize) -> V3 {
        let s = self.s();
        if s.spatial() {
            RelativePosition::galactic_relative(&self.bodies, id, s.cam.target, s.time)
        } else {
            relative(&self.bodies, id, s.cam.target, s.time).p
        }
    }
    fn history_target(&self, key: &Key) -> V3 {
        let s = self.s();
        if key.spatial {
            RelativePosition::galactic(&self.bodies, s.cam.target, key.origin, key.time)
                .position(s.time)
        } else {
            relative(&self.bodies, s.cam.target, s.origin, s.time).p
        }
    }
    fn fit_history(&mut self, rect: egui::Rect) {
        let mut low = V3(0., 0., 0.);
        let mut high = low;
        let mut include = |p: V3| {
            low = V3(low.0.min(p.0), low.1.min(p.1), low.2.min(p.2));
            high = V3(high.0.max(p.0), high.1.max(p.1), high.2.max(p.2));
        };
        if let Some(batch) = self
            .batch
            .as_ref()
            .filter(|b| self.show_tracks && b.key.compatible(&self.trajectory_key()))
        {
            let target = self.history_target(&batch.key);
            for t in batch.tracks.iter().filter(|t| self.s().trails[t.id]) {
                include(t.bounds_min - target);
                include(t.bounds_max - target);
                if let Some((_, recent)) = &t.recent {
                    include(recent.bounds_min - target);
                    include(recent.bounds_max - target);
                }
            }
        }
        include(self.position_in_view(self.s().selected));
        include(self.position_in_view(self.s().origin));
        let extent = (high - low).norm() * 0.5;
        let default = if self.scene == 1 {
            16_000. * PC_AU
        } else {
            40.
        };
        let cam = &mut self.sm().cam;
        cam.pan = (low + high) * 0.5;
        cam.zoom = if extent > 1e-8 {
            (extent * 1.30 * f64::from((rect.height() / rect.width()).max(1.))).clamp(1e-7, 1e11)
        } else {
            default
        };
    }
    fn accept_batch(&mut self, b: Batch) {
        if b.generation != self.generation {
            return;
        }
        if self
            .requested
            .as_ref()
            .is_none_or(|key| !b.key.compatible(key) || b.key.time != key.time)
        {
            return;
        }
        if b.complete {
            self.busy = false;
            self.worker.remember(&b);
        }
        if let Some(start) = self.switch_start.take() {
            self.last_latency = start.elapsed().as_secs_f64() * 1000.;
        }
        // A preview of a newer epoch must never downgrade a completed curve.
        if b.complete || self.batch.as_ref().is_none_or(|old| !old.complete) {
            self.batch = Some(b);
        }
    }
    fn trajectories(&mut self) {
        while let Ok(b) = self.worker.results.try_recv() {
            self.accept_batch(b);
        }
        let key = self.trajectory_key();
        let incompatible = self.requested.as_ref().is_none_or(|k| !k.compatible(&key));
        let time_changed = self.requested.as_ref().is_none_or(|k| k.time != key.time);
        if incompatible
            || time_changed
                && (!self.s().playing
                    || !self.busy && self.last_request.elapsed() > Duration::from_millis(66))
        {
            self.request_history(key);
        }
    }
    fn request_history(&mut self, key: Key) {
        let (id, hit) = self.worker.request(key.clone());
        self.generation = id;
        self.requested = Some(key.clone());
        self.last_request = Instant::now();
        self.busy = hit.is_none();
        if let Some(b) = hit {
            if let Some(start) = self.switch_start.take() {
                self.last_latency = start.elapsed().as_secs_f64() * 1000.;
            }
            self.batch = Some(b);
        } else if self.batch.as_ref().is_none_or(|b| !b.key.compatible(&key)) {
            // A mode change needs current-window data in the same frame.
            // Never show the previous mode's window while awaiting the worker.
            let start = Instant::now();
            let tracks = key
                .objects
                .iter()
                .map(|&id| sample(&self.bodies, &key, id, 256))
                .collect();
            self.batch = Some(Batch {
                generation: id,
                key,
                tracks,
                complete: false,
                elapsed: start.elapsed(),
            });
        }
    }
    fn central(&mut self, ctx: &egui::Context) {
        egui::CentralPanel::default()
            .frame(egui::Frame::NONE.fill(BASE))
            .show(ctx, |ui| {
                let footer = if self.guide.is_some() && self.guide_rect.is_none() {
                    135.
                } else if self.guide.is_some() {
                    self.footer_height.max(98.)
                } else {
                    0.
                };
                let canvas = Vec2::new(
                    ui.available_width(),
                    (ui.available_height() - footer).max(120.),
                );
                let (rect, response) =
                    ui.allocate_exact_size(canvas, egui::Sense::click_and_drag());
                self.viewport_pixels = rect.height() as f64 * ctx.pixels_per_point() as f64;
                self.canvas_rect = rect;
                if response.hovered() {
                    let scroll = ui.input(|i| i.smooth_scroll_delta.y);
                    if scroll != 0. {
                        let c = &mut self.sm().cam;
                        c.zoom = (c.zoom * (-scroll as f64 * 0.002).exp()).clamp(1e-7, 1e11);
                    }
                    if response.dragged_by(egui::PointerButton::Primary)
                        || response.dragged_by(egui::PointerButton::Secondary)
                    {
                        let delta = ui.input(|i| i.pointer.delta());
                        let pan = ui.input(|i| i.modifiers.shift || i.pointer.secondary_down());
                        let c = &mut self.sm().cam;
                        if pan {
                            let (r, u, _) = c.axes();
                            let scale = c.scale(rect);
                            c.pan = c.pan
                                + r * (-delta.x as f64 / scale)
                                + u * (delta.y as f64 / scale);
                        } else {
                            c.yaw -= delta.x as f64 * 0.007;
                            c.pitch = (c.pitch + delta.y as f64 * 0.007).clamp(-1.570796, 1.570796);
                        }
                    }
                }
                self.trajectories();
                let p = ui.painter_at(rect);
                view::backdrop(&p, rect);
                let s = &self.scenes[self.scene];
                let cam = &s.cam;
                let projector = cam.projector(rect);
                let center = self.position_in_view(GALAXY);
                let origin = self.position_in_view(s.origin);
                if self.scene == 1 {
                    view::galaxy(&p, rect, cam, center, s.spatial());
                    if s.cam.perspective {
                        view::galactic_center_indicator(&p, rect, cam, center);
                    }
                }
                view::grid(&p, rect, cam, origin, self.show_grid, self.show_axes);
                if self.show_asteroids {
                    view::asteroid_belt(
                        &p,
                        rect,
                        cam,
                        self.position_in_view(0),
                        s.time,
                        self.show_labels,
                    );
                }
                if self.show_tracks {
                    if let Some(batch) = &self.batch {
                        let target = self.history_target(&batch.key);
                        for track in &batch.tracks {
                            if !s.trails[track.id] {
                                continue;
                            }
                            view::history(
                                &p,
                                rect,
                                cam,
                                track,
                                &batch.key,
                                s.time,
                                target,
                                track.id == s.selected,
                                view::color(self.bodies[track.id].color),
                                &mut self.history_cache,
                            );
                        }
                    } else {
                        self.history_cache.clear();
                    }
                } else {
                    self.history_cache.clear();
                }
                let mut objects = Vec::new();
                for (i, b) in self.bodies.iter().enumerate() {
                    if self.scene == 0
                        && b.kind == "教学示意对象"
                        && i != s.selected
                        && i != s.origin
                        && i != cam.target
                    {
                        continue;
                    }
                    let q = self.position_in_view(i);
                    let Some(magnification) = projector.magnification(q) else {
                        continue;
                    };
                    let pos = projector.project(q);
                    if !rect.expand(60.).contains(pos) {
                        continue;
                    }
                    if self.scene == 1 && cam.zoom > 100. * PC_AU && b.parent.is_some() {
                        continue;
                    }
                    if matches!(b.kind, "彗星" | "小行星" | "矮行星")
                        && !s.trails[i]
                        && i != s.selected && i != s.origin && i != cam.target
                    {
                        continue;
                    }
                    if b.kind == "卫星" && i != s.selected && i != s.origin && i != cam.target {
                        if let Some(parent) = b.parent {
                            let par = cam.project(self.position_in_view(parent), rect);
                            if par.distance(pos) < 18. {
                                continue;
                            }
                        }
                    }
                    let min = if i == 0 {
                        28.
                    } else if i == s.selected || i == s.origin {
                        15.
                    } else if b.kind == "行星" {
                        6.5
                    } else if b.kind == "教学示意对象" {
                        7.
                    } else {
                        4.
                    };
                    let radius = ((b.radius_km / AU_KM * cam.scale(rect) * 20.) as f32)
                        .clamp(min, if i == s.selected { 96. } else { 40. });
                    let radius = (radius * magnification as f32).clamp(2., 110.);
                    objects.push((i, pos, radius, cam.depth(q)));
                }
                objects.sort_by(|a, b| a.3.total_cmp(&b.3));
                for &(i, pos, radius, _) in &objects {
                    let texture = self.textures.get(ctx, &self.bodies[i].name);
                    view::sphere(&p, pos, radius, &self.bodies[i], s.time, cam, texture);
                    if i == s.selected {
                        p.circle_stroke(
                            pos,
                            radius + 5.,
                            Stroke::new(1.45_f32, view::color(self.bodies[i].color)),
                        );
                    }
                }
                if self.show_origin {
                    let pos = cam.project(origin, rect);
                    if rect.contains(pos) {
                        let min_radius = if s.origin == 0 { 49. } else { 34. };
                        let radius = objects
                            .iter()
                            .find(|object| object.0 == s.origin)
                            .map_or(min_radius, |object| (object.2 + 12.).max(min_radius));
                        p.circle_stroke(pos, radius, Stroke::new(1_f32, view::alpha(TEAL, 125)));
                        p.circle_stroke(
                            pos,
                            radius + 6.,
                            Stroke::new(1_f32, view::alpha(TEAL, 60)),
                        );
                        if s.origin == GALAXY && self.show_labels {
                            view::origin_label(
                                &p,
                                rect,
                                pos + Vec2::new(radius + 10., 0.),
                                "银河中心 · 原点",
                            );
                        }
                        for (a, b) in [
                            (Vec2::new(-radius - 8., 0.), Vec2::new(-radius + 3., 0.)),
                            (Vec2::new(radius - 3., 0.), Vec2::new(radius + 8., 0.)),
                            (Vec2::new(0., -radius - 8.), Vec2::new(0., -radius + 3.)),
                            (Vec2::new(0., radius - 3.), Vec2::new(0., radius + 8.)),
                        ] {
                            p.line_segment([pos + a, pos + b], Stroke::new(1.0_f32, TEAL));
                        }
                    }
                }
                if self.show_labels {
                    view::labels(
                        &p,
                        rect,
                        &self.bodies,
                        &objects,
                        s.selected,
                        if self.show_origin { s.origin } else { GALAXY },
                        self.scene == 1 && cam.zoom > 100. * PC_AU,
                    );
                }
                if self.show_velocity && s.selected < self.bodies.len() {
                    let q = self.position_in_view(s.selected);
                    let a = cam.project(q, rect);
                    let vel = relative(&self.bodies, s.selected, s.origin, s.time).v;
                    if vel.norm() > 0. {
                        let (right, up, _) = cam.axes();
                        let km = vel.norm() * AU_KM / 86400.;
                        let length = (km + 1.).ln() * 22. * self.velocity_scale;
                        let v = Vec2::new(vel.dot(right) as f32, -vel.dot(up) as f32)
                            / vel.norm() as f32
                            * length as f32;
                        view::arrow(&p, rect, a, a + v, TEAL);
                        if rect.contains(a + v) {
                            p.text(
                                a + v + Vec2::new(4., -4.),
                                egui::Align2::LEFT_BOTTOM,
                                "相对速度 · 独立比例",
                                egui::FontId::proportional(11.),
                                TEAL,
                            );
                        }
                    }
                }
                let clicked = if response.clicked() {
                    response.interact_pointer_pos().and_then(|pos| {
                        objects
                            .iter()
                            .rev()
                            .find(|(_, pt, rad, _)| pos.distance(*pt) < rad + 10.)
                            .map(|o| o.0)
                    })
                } else {
                    None
                };
                if let Some(i) = clicked {
                    self.sm().selected = i;
                }
                self.viewport_hud(ui, rect);
                let footer_start = ui.cursor().min.y;
                if self.guide.is_some() {
                    egui::Frame::NONE
                        .fill(BASE)
                        .inner_margin(egui::Margin::symmetric(20, 7))
                        .show(ui, |ui| self.guide_panel(ui));
                } else {
                    self.guide_rect = None;
                }
                self.footer_height = ui.cursor().min.y - footer_start;
            });
    }
    fn help(&mut self, ctx: &egui::Context) {
        egui::Window::new("模型说明与使用帮助").open(&mut self.help).default_width(640.).default_height(540.).vscroll(true).show(ctx,|ui|{
            ui.heading("同一运动，不同坐标表示");
            for text in [
                "参考原点与镜头目标独立。选择名称只查看信息；「设为参考原点」改变坐标表示；「镜头跟随」只改变观察位置。",
                "固定方向轴：X/Y 为教学基准平面，Z 为法向；坐标轴不跟随天体公转或自转。3D 银河运动用 Gaia 的银河坐标矩阵和 J2000 黄赤交角转换到黄道坐标。",
                "相对位置 qᵢ(t)=pᵢ(t)−pₒ(t)；相对速度 uᵢ(t)=vᵢ(t)−vₒ(t)。速度大小是三维速度差向量的长度，不是距离变化率。",
                "历史轨迹覆盖当前模型时刻之前的窗口，起点可为负模型时间。倒放仍展示当前时刻之前的历史。切换原点使用每个历史时刻的原点位置重新计算。轨迹暗到亮为旧到新。播放时历史后台定期更新，画面标明其末端时刻。",
                "把天体设为原点，没有消除它在原模型中的加速度或受到的力。随公转天体平移的参考系通常是非惯性系，即使坐标轴不旋转也不能直接当作惯性系。",
                "地心表示中的复杂轨迹来自相对运动，不能据此判断所有天体在动力学上都由地球主导。",
                "这里展示统一模型时间下的几何位置；实际收到的星光还涉及传播时间。首版不是完整相对论观察模拟。",
                "太阳系：使用 JPL Table 1 参考根数构造固定开普勒椭圆；周期采用 NASA/JPL 近似值。不包含根数长期变化、摄动或实时多体引力。把地月质心椭圆近似用于地球中心。模型时间零点仅为模型初始相位，不对应声称的历史日期。",
                "卫星：平均半长轴、偏心率和周期采用 NASA/JPL 数值；轨道朝向、初相位、轴向为教学简化，不模拟进动与潮汐摄动。自转周期取公转周期，偏心轨道仍可能呈现几何天平动。",
                "银河：太阳半径 8.2 kpc、周期 2.3 亿年；四颗示踪星完全虚构。银河轮廓为示意背景，中心是参考标记，不代表一颗恒星或单点引力源。太阳系整体随太阳移动，局部轨道作为周期教学模型延续。该模型在整个可操作时间范围内仅用于教学，不作百万年精密预报。",
                "天体球体半径为便于观察而放大；正交视图使用线性比例，3D 标尺对应焦平面。太阳、八大行星和月球使用 Solar System Scope 的 2K 影像合成纹理（CC BY 4.0），基于 NASA 资料，部分区域补全。金星是表面合成图。其他对象暂无影像纹理时显示示意外观，环与照明为教学表现。",
                "轨迹长度滑条同时控制历史轨迹和实时尾迹。以太阳为原点时，可在外行星详情中选择显示一周；相对轨迹不强制闭合。速度菜单含每秒推进 1 秒的现实速率。历史采样依据相关最快公转周期约每周期 64 个间隔，最低 128 点，默认上限 16384，可调到 32768。超出预算会提示细节不足；请缩短时间窗。低分辨率预览期间显示更新状态。模型太阳系时间限制为 ±1 万年，银河场景限制为 ±10 亿年，均不宣称是原始来源的星历有效范围。",
            ] {ui.label(text);ui.add_space(7.);}
            ui.hyperlink_to("影像纹理：Solar System Scope / CC BY 4.0","https://www.solarsystemscope.com/textures/");
            ui.hyperlink_to("JPL 行星近似位置与根数","https://ssd.jpl.nasa.gov/planets/approx_pos.html");
            ui.label("快捷键：空格播放／暂停；Shift + 空格反向播放；左／右方向键步进一天；Home 回到时间零点。");
            ui.hyperlink_to("ESA：Gaia 银河坐标变换", "https://gea.esac.esa.int/archive/documentation/GDR3/Data_processing/chap_cu3ast/sec_cu3ast_intro/ssec_cu3ast_intro_tansforms.html");
            ui.hyperlink_to("ESA：主小行星带", "https://www.esa.int/media/small-objects-in-the-solar-system");
            ui.hyperlink_to("NASA 行星事实表","https://nssdc.gsfc.nasa.gov/planetary/factsheet/");
            ui.hyperlink_to("JPL 卫星平均根数","https://ssd.jpl.nasa.gov/sats/elem/");
            ui.hyperlink_to("JPL 小天体轨道根数","https://ssd.jpl.nasa.gov/sb/elem_tables.html");
        });
    }
}
fn metric(ui: &mut egui::Ui, label: &str, value: String) {
    ui.horizontal_wrapped(|ui| {
        ui.label(RichText::new(label).small().color(MUTED));
        ui.label(value);
    });
}
#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::Pos2;
    #[test]
    fn galactic_center_moves_in_sun_cameras_and_can_be_recentered_without_changing_reference() {
        let ctx = egui::Context::default();
        let mut app = Explorer::create(&ctx);
        app.switch_scene(1);
        app.set_origin(3);
        app.focus(0);
        app.sm().cam.perspective = true;
        let first = app.position_in_view(GALAXY);
        app.sm().time = 20e6 * YEAR;
        let next = app.position_in_view(GALAXY);
        assert!((next - first).norm() > 1000. * PC_AU);
        app.focus_galactic_center();
        assert_eq!(app.s().origin, 3);
        assert_eq!(app.position_in_view(GALAXY).norm(), 0.);
        assert_eq!(app.s().cam.pan.norm(), 0.);
    }
    #[test]
    fn expanding_the_slider_to_ten_times_preserves_the_physical_length() {
        let (window, maximum) = history_slider_end(10. * YEAR, 10. * YEAR);
        assert_eq!(maximum, 100. * YEAR);
        assert_eq!(window / maximum, 0.1);
        let (window, maximum) = history_slider_end(100. * YEAR, maximum);
        assert_eq!(maximum, 1000. * YEAR);
        assert_eq!(window / maximum, 0.1);
        assert_eq!(
            history_slider_end(MAX_HISTORY, MAX_HISTORY),
            (MAX_HISTORY, MAX_HISTORY)
        );
    }
    fn mode_frame(app: &mut Explorer, ctx: &egui::Context, events: Vec<egui::Event>) {
        let _ = ctx.run(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    Pos2::ZERO,
                    Vec2::new(1920., 1080.),
                )),
                events,
                ..Default::default()
            },
            |ctx| app.bottom(ctx),
        );
    }
    fn click_mode(app: &mut Explorer, ctx: &egui::Context, mode: usize) {
        let pos = app.mode_rects[mode].center();
        for pressed in [true, false] {
            mode_frame(
                app,
                ctx,
                vec![
                    egui::Event::PointerMoved(pos),
                    egui::Event::PointerButton {
                        pos,
                        button: egui::PointerButton::Primary,
                        pressed,
                        modifiers: egui::Modifiers::NONE,
                    },
                ],
            );
        }
    }
    #[test]
    fn actual_mode_buttons_keep_data_and_restore_both_windows_on_repeated_clicks() {
        let ctx = egui::Context::default();
        let mut app = Explorer::create(&ctx);
        app.set_origin(3);
        app.sm().time = 1234.;
        app.trajectories();
        mode_frame(&mut app, &ctx, vec![]);
        for round in 0..12 {
            click_mode(&mut app, &ctx, 1);
            assert!(app.s().live, "live click {round} did not activate");
            assert_eq!(app.s().time, 1234.);
            assert_eq!(app.s().window, if round == 0 { 90. } else { 7. });
            assert!(app
                .batch
                .as_ref()
                .is_some_and(|b| !b.tracks.is_empty() && b.key.window == app.s().window));
            app.sm().window = 7.;
            click_mode(&mut app, &ctx, 0);
            assert!(!app.s().live);
            assert_eq!(
                app.s().window,
                5. * YEAR,
                "full history must not inherit the short tail"
            );
            assert!(app
                .batch
                .as_ref()
                .is_some_and(|b| !b.tracks.is_empty() && b.key.window == 5. * YEAR));
            let generation = app.generation;
            click_mode(&mut app, &ctx, 0);
            assert_eq!(
                app.generation, generation,
                "active-mode click must not clear or restart history"
            );
        }
    }
    #[test]
    fn entering_live_must_not_leave_a_blank_history_frame() {
        let ctx = egui::Context::default();
        let mut app = Explorer::create(&ctx);
        app.start_live();
        assert!(app.batch.as_ref().is_some_and(|b| !b.tracks.is_empty()));
    }
    #[test]
    fn live_mode_starts_short_and_preserves_later_tail_settings() {
        let ctx = egui::Context::default();
        let mut app = Explorer::create(&ctx);
        app.sm().time = 123.;
        app.start_live();
        assert!(app.s().live && app.s().playing);
        assert_eq!(app.s().time, 123.);
        assert_eq!(app.s().window, 90.);
        app.sm().window = 7.;
        app.start_full();
        app.start_live();
        assert_eq!(app.s().window, 7.);
        app.switch_scene(1);
        assert!(!app.s().live);
        app.start_live();
        assert_eq!(app.s().window, 1e7 * YEAR);
        app.switch_scene(0);
        assert_eq!(app.s().window, 7.);
    }
    #[test]
    fn coarse_updates_never_replace_completed_history() {
        let ctx = egui::Context::default();
        let mut app = Explorer::create(&ctx);
        app.trajectories();
        let k = app.requested.clone().unwrap();
        let generation = app.generation;
        let full = Batch {
            generation,
            key: k.clone(),
            tracks: vec![sample(&app.bodies, &k, 3, 8192)],
            complete: true,
            elapsed: Duration::ZERO,
        };
        app.accept_batch(full);
        let next = Key {
            time: k.time + 1.,
            ..k
        };
        app.requested = Some(next.clone());
        app.generation += 1;
        let coarse = Batch {
            generation: app.generation,
            key: next,
            tracks: Vec::new(),
            complete: false,
            elapsed: Duration::ZERO,
        };
        app.accept_batch(coarse);
        assert!(app.batch.as_ref().unwrap().complete);
    }
    #[test]
    fn seek_clears_and_cancels_history_before_next_render() {
        let ctx = egui::Context::default();
        let mut app = Explorer::create(&ctx);
        app.trajectories();
        let key = app.requested.clone().unwrap();
        let old_generation = app.generation;
        let late = Batch {
            generation: old_generation,
            key,
            tracks: Vec::new(),
            complete: true,
            elapsed: Duration::ZERO,
        };
        app.seek(500.);
        app.accept_batch(late);
        assert_eq!(app.s().time, 500.);
        assert!(app.batch.is_none());
        assert!(app.requested.is_none());
        assert!(!app.s().playing);
        assert!(app.generation > old_generation);
    }
    #[test]
    fn guide_is_docked_outside_the_canvas_at_standard_and_small_sizes() {
        for size in [
            Vec2::new(1060., 700.),
            Vec2::new(1280., 720.),
            Vec2::new(1920., 1080.),
        ] {
            let ctx = egui::Context::default();
            let mut app = Explorer::create(&ctx);
            for id in 0..3 {
                app.guide(id);
                for _ in 0..3 {
                    let input = egui::RawInput {
                        screen_rect: Some(egui::Rect::from_min_size(Pos2::ZERO, size)),
                        ..Default::default()
                    };
                    let _ = ctx.run(input, |ctx| {
                        app.top(ctx);
                        app.bottom(ctx);
                        app.left(ctx);
                        app.right(ctx);
                        app.central(ctx);
                    });
                }
                let guide = app.guide_rect.unwrap();
                assert!(
                    guide.top() >= app.canvas_rect.bottom(),
                    "guide overlaps canvas: {size:?}"
                );
                assert!(guide.bottom() < size.y, "guide escapes window: {size:?}");
                assert!(app.canvas_rect.width() > 350.);
            }
        }
    }
    #[test]
    fn compact_layout_collapses_panels_without_losing_desktop_choices_or_scene() {
        let ctx = egui::Context::default();
        let mut app = Explorer::create(&ctx);
        app.set_origin(3);
        app.sm().time = 710.;
        fn frame(app: &mut Explorer, ctx: &egui::Context, size: Vec2) {
            let _ = ctx.run(
                egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(Pos2::ZERO, size)),
                    ..Default::default()
                },
                |ctx| {
                    app.top(ctx);
                    app.bottom(ctx);
                    app.left(ctx);
                    app.right(ctx);
                    app.central(ctx);
                },
            );
        }
        frame(&mut app, &ctx, Vec2::new(1920., 1080.));
        assert!(app.canvas_rect.width() < 1450.);
        frame(&mut app, &ctx, Vec2::new(1060., 700.));
        assert!(app.compact && app.canvas_rect.width() > 1040.);
        assert!(app.canvas_rect.top() >= 80. && app.canvas_rect.bottom() <= 601.);
        app.compact_inspector = true;
        frame(&mut app, &ctx, Vec2::new(1060., 700.));
        assert!(app.canvas_rect.width() < 800.);
        frame(&mut app, &ctx, Vec2::new(1920., 1080.));
        assert!(!app.compact && app.show_catalog && app.show_inspector);
        assert_eq!((app.s().origin, app.s().time), (3, 710.));
    }
    #[test]
    fn origin_switch_preserves_time_phase_speed_window_and_camera() {
        let ctx = egui::Context::default();
        let mut app = Explorer::create(&ctx);
        app.sm().time = 123.25;
        app.sm().speed = YEAR;
        app.sm().window = 20. * YEAR;
        app.sm().cam.yaw = 0.7;
        app.sm().cam.pitch = 0.4;
        app.sm().cam.zoom = 0.008;
        let initial = app.s().clone();
        let spin = spin_angle(&app.bodies[9], initial.time);
        for id in [3, 9, 0, 9] {
            app.set_origin(id);
            let s = app.s();
            assert_eq!(s.origin, id);
            assert_eq!(s.cam.target, id);
            assert_eq!(s.time, initial.time);
            assert_eq!(s.speed, initial.speed);
            assert_eq!(s.window, initial.window);
            assert_eq!(s.cam.zoom, initial.cam.zoom);
            assert_eq!(s.cam.yaw, initial.cam.yaw);
            assert_eq!(s.cam.pitch, initial.cam.pitch);
            assert_eq!(spin, spin_angle(&app.bodies[9], s.time));
        }
    }
    #[test]
    fn selection_and_camera_do_not_change_reference_and_scenes_keep_independent_state() {
        let ctx = egui::Context::default();
        let mut app = Explorer::create(&ctx);
        app.sm().time = 543.;
        app.sm().window = 30.;
        app.sm().speed = YEAR;
        app.sm().selected = 9;
        app.focus(9);
        app.near_selected();
        assert_eq!(app.s().origin, 0);
        app.switch_scene(1);
        assert_eq!(app.s().time, 0.);
        assert_eq!(app.s().origin, GALAXY);
        app.sm().time = 1e8 * YEAR;
        app.switch_scene(0);
        assert_eq!(app.s().time, 543.);
        assert_eq!(app.s().window, 30.);
        assert_eq!(app.s().speed, YEAR);
        assert_eq!(app.s().cam.target, 9);
    }
    #[test]
    fn all_guides_and_panels_render_in_headless_egui() {
        let ctx = egui::Context::default();
        let mut app = Explorer::create(&ctx);
        for i in 0..3 {
            app.guide(i);
            for _ in 0..3 {
                let input = egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        Pos2::ZERO,
                        Vec2::new(1600., 960.),
                    )),
                    ..Default::default()
                };
                let output = ctx.run(input, |ctx| {
                    app.top(ctx);
                    app.bottom(ctx);
                    app.left(ctx);
                    app.right(ctx);
                    app.trajectories();
                    app.central(ctx);
                });
                assert!(!output.shapes.is_empty());
            }
        }
    }
}
impl eframe::App for Explorer {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let start = Instant::now();
        if !self.ui_initialized {
            if self.screenshot.is_some() || self.benchmark.is_some() {
                ctx.set_pixels_per_point(1.);
            } else {
                ctx.set_zoom_factor(self.ui_scale);
            }
            self.ui_initialized = true;
        }
        if !self.viewport_sized
            && (self.screenshot.is_some() || self.benchmark.is_some())
            && self.started.elapsed() > Duration::from_millis(250)
        {
            let scale = ctx.pixels_per_point();
            ctx.send_viewport_cmd(egui::ViewportCommand::MinInnerSize(Vec2::new(
                1000. / scale,
                680. / scale,
            )));
            ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(Vec2::new(
                self.screenshot_size[0] / scale,
                self.screenshot_size[1] / scale,
            )));
            self.viewport_sized = true;
        }
        let elapsed = self.last_tick.elapsed().as_secs_f64();
        self.last_tick = start;
        self.fps.push_back(elapsed);
        if self.fps.len() > 90 {
            self.fps.pop_front();
        }
        if self.s().playing {
            let s = self.sm();
            s.time += elapsed.min(0.2) * s.speed * s.direction;
            let limit = if self.scene == 1 {
                1e9 * YEAR
            } else {
                10000. * YEAR
            };
            if self.s().time.abs() > limit {
                let s = self.sm();
                s.time = s.time.clamp(-limit, limit);
                s.playing = false;
            }
        }
        if !ctx.wants_keyboard_input() {
            let (toggle, backward, forward, zero, reverse) = ctx.input(|i| {
                (
                    i.key_pressed(egui::Key::Space),
                    i.key_pressed(egui::Key::ArrowLeft),
                    i.key_pressed(egui::Key::ArrowRight),
                    i.key_pressed(egui::Key::Home),
                    i.modifiers.shift,
                )
            });
            if toggle {
                let s = self.sm();
                if reverse {
                    s.direction = -s.direction;
                    s.playing = true;
                } else {
                    s.playing = !s.playing;
                }
            }
            if backward || forward {
                self.seek(self.s().time + if backward { -1. } else { 1. });
            }
            if zero {
                self.seek(0.);
            }
        }
        self.top(ctx);
        self.bottom(ctx);
        self.left(ctx);
        self.right(ctx);
        self.central(ctx);

        self.help(ctx);
        if let Some(path) = &self.screenshot {
            let captured = ctx.input(|i| {
                i.events.iter().find_map(|e| {
                    if let egui::Event::Screenshot { image, .. } = e {
                        Some(image.clone())
                    } else {
                        None
                    }
                })
            });
            if let Some(image) = captured {
                let rgba: Vec<u8> = image.pixels.iter().flat_map(|c| c.to_array()).collect();
                image::save_buffer(
                    path,
                    &rgba,
                    image.size[0] as u32,
                    image.size[1] as u32,
                    image::ColorType::Rgba8,
                )
                .expect("保存验收截图失败");
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            } else if !self.screenshot_requested
                && self.started.elapsed() > Duration::from_secs(2)
                && !self.busy
            {
                ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(egui::UserData::default()));
                self.screenshot_requested = true;
            }
        }
        let sample_count = self
            .batch
            .as_ref()
            .map_or(0, |b| b.tracks.iter().map(|t| t.points.len()).sum());
        if let Some(run) = &mut self.benchmark {
            if run.frame(
                elapsed,
                start.elapsed().as_secs_f64(),
                self.busy,
                self.last_latency,
                ctx,
                sample_count,
            ) {
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
        }
        if self.s().playing || self.busy || self.benchmark.is_some() {
            ctx.request_repaint();
        } else {
            ctx.request_repaint_after(Duration::from_millis(100));
        }
    }
}
