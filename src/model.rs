//! Distances: AU; model time: days; velocities: AU/day. Pure, reversible evaluation.
use std::f64::consts::TAU;
use std::ops::{Add, Mul, Sub};

pub const AU_KM: f64 = 149_597_870.7;
pub const YEAR: f64 = 365.25;
pub const PC_AU: f64 = 206_264.806_247;
pub const GALAXY: usize = usize::MAX;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct V3(pub f64, pub f64, pub f64);
impl Add for V3 {
    type Output = Self;
    fn add(self, b: Self) -> Self {
        Self(self.0 + b.0, self.1 + b.1, self.2 + b.2)
    }
}
impl Sub for V3 {
    type Output = Self;
    fn sub(self, b: Self) -> Self {
        Self(self.0 - b.0, self.1 - b.1, self.2 - b.2)
    }
}
impl Mul<f64> for V3 {
    type Output = Self;
    fn mul(self, b: f64) -> Self {
        Self(self.0 * b, self.1 * b, self.2 * b)
    }
}
impl V3 {
    pub fn dot(self, b: Self) -> f64 {
        self.0 * b.0 + self.1 * b.1 + self.2 * b.2
    }
    pub fn norm(self) -> f64 {
        self.dot(self).sqrt()
    }
    pub fn cross(self, b: Self) -> Self {
        Self(
            self.1 * b.2 - self.2 * b.1,
            self.2 * b.0 - self.0 * b.2,
            self.0 * b.1 - self.1 * b.0,
        )
    }
    pub fn unit(self) -> Self {
        self * (1.0 / self.norm().max(1e-100))
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct State {
    pub p: V3,
    pub v: V3,
}
impl Add for State {
    type Output = Self;
    fn add(self, b: Self) -> Self {
        Self {
            p: self.p + b.p,
            v: self.v + b.v,
        }
    }
}
impl Sub for State {
    type Output = Self;
    fn sub(self, b: Self) -> Self {
        Self {
            p: self.p - b.p,
            v: self.v - b.v,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Orbit {
    pub a: f64,
    pub e: f64,
    pub period: f64,
    pub inclination: f64,
    pub node: f64,
    pub peri: f64,
    pub phase: f64,
}
impl Orbit {
    fn eccentric_anomaly(&self, t: f64) -> f64 {
        // Reduce time before multiplying: stable even in the million-year teaching scene.
        let m = (self.phase + TAU * (t / self.period).rem_euclid(1.0)).rem_euclid(TAU);
        if self.e == 0.0 {
            return m;
        }
        let m = if m > TAU / 2.0 { m - TAU } else { m };
        // For Halley-like eccentricities, starting at M can overshoot near perihelion.
        let mut anomaly = if self.e >= 0.8 { (TAU / 2.0).copysign(m) } else { m };
        for _ in 0..24 {
            let (s, c) = anomaly.sin_cos();
            let step = (anomaly - self.e * s - m) / (1.0 - self.e * c);
            anomaly -= step;
            if step.abs() < 1e-14 {
                break;
            }
        }
        anomaly
    }
    pub fn state(&self, t: f64) -> State {
        let (s, c) = self.eccentric_anomaly(t).sin_cos();
        let b = (1.0 - self.e * self.e).sqrt();
        let rate = TAU / self.period / (1.0 - self.e * c);
        State {
            p: self.rotate(V3(self.a * (c - self.e), self.a * b * s, 0.0)),
            v: self.rotate(V3(-self.a * s * rate, self.a * b * c * rate, 0.0)),
        }
    }
    fn rotate(&self, p: V3) -> V3 {
        let (s, c) = self.peri.sin_cos();
        let x = c * p.0 - s * p.1;
        let y = s * p.0 + c * p.1;
        let (si, ci) = self.inclination.sin_cos();
        let (sn, cn) = self.node.sin_cos();
        V3(cn * x - sn * ci * y, sn * x + cn * ci * y, si * y)
    }
}

#[derive(Clone, Debug)]
pub struct Body {
    pub name: String,
    pub kind: &'static str,
    pub parent: Option<usize>,
    pub orbit: Orbit,
    pub spin: f64,
    pub radius_km: f64,
    pub color: [u8; 3],
    pub tilt: f64,
    pub source: &'static str,
}
pub fn name(bodies: &[Body], id: usize) -> &str {
    bodies.get(id).map_or("银河模型中心", |b| b.name.as_str())
}
pub fn spin_angle(body: &Body, t: f64) -> f64 {
    TAU * (t / body.spin).rem_euclid(1.0)
}

pub fn ancestors(bodies: &[Body], id: usize) -> Vec<usize> {
    let mut ids = Vec::new();
    let mut current = Some(id);
    while let Some(i) = current {
        if i >= bodies.len() {
            break;
        }
        ids.push(i);
        current = bodies[i].parent;
    }
    ids
}
/// Cancel a common ancestor *before* adding galaxy-scale numbers.
pub fn relative(bodies: &[Body], id: usize, origin: usize, t: f64) -> State {
    if id == origin {
        return State::default();
    }
    let a = ancestors(bodies, id);
    let b = ancestors(bodies, origin);
    let mut out = State::default();
    for &i in &a {
        if b.contains(&i) {
            break;
        }
        out = out + bodies[i].orbit.state(t);
    }
    for &i in &b {
        if a.contains(&i) {
            break;
        }
        out = out - bodies[i].orbit.state(t);
    }
    out
}
pub fn fastest_period(bodies: &[Body], id: usize, origin: usize) -> f64 {
    let a = ancestors(bodies, id);
    let b = ancestors(bodies, origin);
    a.iter()
        .chain(b.iter())
        .filter(|i| !(a.contains(i) && b.contains(i)))
        .map(|i| bodies[*i].orbit.period)
        .fold(f64::INFINITY, f64::min)
}

/// Prepared, position-only path. Common ancestors and fixed rotations are removed
/// once, rather than allocating paths and computing velocities for every sample.
pub struct RelativePosition {
    terms: Vec<PositionOrbit>,
    motion: Option<GalacticMotion>,
}
struct GalacticMotion {
    root: Option<Orbit>,
    anchor: Option<Orbit>,
    shared_root: bool,
    epoch: f64,
}

/// Internal +X is the Sun's outward radial direction and +Y follows
/// Galactic rotation. Convert via the Gaia Galactic/ICRS matrix and
/// the mean J2000 obliquity; the simplified orbit itself is unchanged.
pub fn galactic_to_ecliptic(p: V3) -> V3 {
    // Transpose of the ICRS-to-Galactic matrix (Gaia DR3 §4.1.7).
    let q = V3(
        0.054_875_560_416_215_4,
        0.873_437_090_234_885,
        0.483_835_015_548_713_2,
    ) * p.0
        + V3(
            0.494_109_427_875_583_7,
            -0.444_829_629_960_011_2,
            0.746_982_244_497_218_9,
        ) * p.1
        + V3(
            0.867_666_149_019_004_7,
            0.198_076_373_431_201_5,
            -0.455_983_776_175_066_9,
        ) * p.2;
    const COS: f64 = 0.917_482_062_069_181_8;
    const SIN: f64 = 0.397_777_155_931_913_7;
    V3(q.0, COS * q.1 + SIN * q.2, -SIN * q.1 + COS * q.2)
}

impl GalacticMotion {
    fn position(&self, time: f64) -> V3 {
        if self.shared_root {
            if let Some(o) = self.root.filter(|o| o.e == 0.) {
                // Difference of circle positions without subtracting two
                // billion-AU coordinates, even for a very short time step.
                let half_delta = 0.5 * TAU * (((time - self.epoch) / o.period) % 1.);
                let phase = o.phase + TAU * (self.epoch / o.period).rem_euclid(1.) + half_delta;
                let (s, c) = phase.sin_cos();
                return galactic_to_ecliptic(
                    o.rotate(V3(-s, c, 0.) * (2. * o.a * half_delta.sin())),
                );
            }
        }
        let p = self.root.map_or(V3::default(), |o| o.state(time).p);
        let anchor = self.anchor.map_or(V3::default(), |o| o.state(self.epoch).p);
        galactic_to_ecliptic(p - anchor)
    }
}
struct PositionOrbit {
    orbit: Orbit,
    x: V3,
    y: V3,
    sign: f64,
}
impl RelativePosition {
    pub fn new(bodies: &[Body], id: usize, origin: usize) -> Self {
        let a = ancestors(bodies, id);
        let b = ancestors(bodies, origin);
        let mut terms = Vec::new();
        for (path, other, sign) in [(&a, &b, 1.0), (&b, &a, -1.0)] {
            for &i in path {
                if other.contains(&i) {
                    break;
                }
                let orbit = bodies[i].orbit;
                terms.push(PositionOrbit {
                    orbit,
                    x: orbit.rotate(V3(1., 0., 0.)),
                    y: orbit.rotate(V3(0., 1., 0.)),
                    sign,
                });
            }
        }
        Self {
            terms,
            motion: None,
        }
    }
    /// Trace in a fixed Galactic frame, translated to a fixed root position
    /// near this batch. Advancing the camera only changes the screen offset.
    pub fn galactic(bodies: &[Body], id: usize, anchor: usize, epoch: f64) -> Self {
        let root = ancestors(bodies, id).last().copied();
        let anchor_root = ancestors(bodies, anchor).last().copied();
        let mut plan = Self::new(bodies, id, root.unwrap_or(GALAXY));
        plan.motion = Some(GalacticMotion {
            root: root.map(|i| bodies[i].orbit),
            anchor: anchor_root.map(|i| bodies[i].orbit),
            shared_root: root.is_some() && root == anchor_root,
            epoch,
        });
        plan
    }
    /// Same-time positions for markers and bodies in the tilted model.
    pub fn galactic_relative(bodies: &[Body], id: usize, origin: usize, time: f64) -> V3 {
        let a = Self::galactic(bodies, id, origin, time);
        let b = Self::galactic(bodies, origin, origin, time);
        a.position(time) - b.position(time)
    }
    pub fn position(&self, t: f64) -> V3 {
        let mut position = V3::default();
        for term in &self.terms {
            let o = &term.orbit;
            let (s, c) = o.eccentric_anomaly(t).sin_cos();
            position = position
                + (term.x * (o.a * (c - o.e)) + term.y * (o.a * (1. - o.e * o.e).sqrt() * s))
                    * term.sign;
        }
        self.motion
            .as_ref()
            .map_or(position, |m| position + m.position(t))
    }
    /// Ignore a frequency only when its entire possible displacement fits within
    /// its share of the screen error budget. Evaluation still includes every term.
    pub fn visible_period(&self, tolerance: f64) -> f64 {
        let root = self.motion.as_ref().and_then(|m| m.root.as_ref());
        let allowance =
            tolerance.max(0.) / (self.terms.len() + usize::from(root.is_some())).max(1) as f64;
        self.terms
            .iter()
            .map(|t| &t.orbit)
            .chain(root)
            .filter(|o| 2. * o.a * (1. + o.e) > allowance)
            .map(|o| o.period * (1. - o.e).powf(1.5) / (1. + o.e).sqrt())
            .fold(f64::INFINITY, f64::min)
    }
    pub fn is_stationary(&self) -> bool {
        self.terms.is_empty() && self.motion.as_ref().is_none_or(|m| m.root.is_none())
    }
}

pub fn demo_bodies() -> Vec<Body> {
    let d = |x: f64| x.to_radians();
    let orb = |a, e, p, inc, node, peri, phase| Orbit {
        a,
        e,
        period: p,
        inclination: d(inc),
        node: d(node),
        peri: d(peri),
        phase: d(phase),
    };
    let mut v = Vec::new();
    v.push(Body {
        name: "太阳".into(),
        kind: "恒星",
        parent: None,
        orbit: orb(8200.0 * PC_AU, 0.0, 230e6 * YEAR, 0.0, 0.0, 0.0, 0.0),
        spin: 25.38,
        radius_km: 695700.0,
        color: [255, 199, 92],
        tilt: d(7.25),
        source: "银河周期及半径：教学设定；自转：NASA Sun Fact Sheet",
    });
    // JPL Table 1 shape/orientation at its reference epoch. Fixed elements, NASA sidereal periods.
    // EM barycenter's ellipse is used as an explicitly approximate Earth-center ellipse.
    let rows = [
        (
            "水星",
            0.38709927,
            0.20563593,
            87.969,
            7.00497902,
            48.33076593,
            77.45779628,
            252.25032350,
            58.646,
            2439.7,
            [181, 165, 151],
            0.034,
        ),
        (
            "金星",
            0.72333566,
            0.00677672,
            224.701,
            3.39467605,
            76.67984255,
            131.60246718,
            181.97909950,
            -243.025,
            6051.8,
            [224, 186, 125],
            2.64,
        ),
        (
            "地球",
            1.00000261,
            0.01671123,
            365.256,
            0.00001531,
            0.0,
            102.93768193,
            100.46457166,
            0.99726968,
            6371.0,
            [83, 176, 255],
            23.439,
        ),
        (
            "火星",
            1.52371034,
            0.09339410,
            686.980,
            1.84969142,
            49.55953891,
            -23.94362959,
            -4.55343205,
            1.025957,
            3389.5,
            [244, 120, 85],
            25.19,
        ),
        (
            "木星",
            5.202887,
            0.04838624,
            4332.589,
            1.30439695,
            100.47390909,
            14.72847983,
            34.39644051,
            0.41354,
            69911.0,
            [215, 175, 139],
            3.13,
        ),
        (
            "土星",
            9.53667594,
            0.05386179,
            10759.22,
            2.48599187,
            113.66242448,
            92.59887831,
            49.95424423,
            0.44401,
            58232.0,
            [222, 207, 156],
            26.73,
        ),
        (
            "天王星",
            19.18916464,
            0.04725744,
            30685.4,
            0.77263783,
            74.01692503,
            170.95427630,
            313.23810451,
            -0.71833,
            25362.0,
            [125, 216, 217],
            82.23,
        ),
        (
            "海王星",
            30.06992276,
            0.00859048,
            60189.0,
            1.77004347,
            131.78422574,
            44.96476227,
            -55.12002969,
            0.67125,
            24622.0,
            [98, 127, 247],
            28.32,
        ),
    ];
    for (n, a, e, p, i, node, peri, l, spin, r, c, tilt) in rows {
        v.push(Body {
            name: n.into(),
            kind: "行星",
            parent: Some(0),
            orbit: orb(a, e, p, i, node, peri - node, l - peri),
            spin,
            radius_km: r,
            color: c,
            tilt: d(tilt),
            source: "JPL 行星近似位置 Table 1 固定根数；NASA 行星事实表周期/半径。无摄动，非星历",
        });
    }
    // Satellite radius/e/period: NASA factsheets and JPL mean elements. Orientation and initial phase are teaching choices.
    let moons = [
        (
            "月球",
            3,
            384400.0,
            0.0549,
            27.321661,
            5.145,
            1737.4,
            [208, 215, 226],
        ),
        (
            "火卫一",
            4,
            9376.0,
            0.0151,
            0.31891023,
            1.075,
            11.1,
            [168, 148, 132],
        ),
        (
            "火卫二",
            4,
            23463.0,
            0.00033,
            1.26244,
            1.788,
            6.2,
            [187, 170, 150],
        ),
        (
            "木卫一",
            5,
            421800.0,
            0.0041,
            1.769138,
            0.036,
            1821.6,
            [237, 199, 102],
        ),
        (
            "木卫二",
            5,
            671100.0,
            0.0094,
            3.551181,
            0.466,
            1560.8,
            [207, 203, 183],
        ),
        (
            "木卫三",
            5,
            1070400.0,
            0.0013,
            7.154553,
            0.177,
            2634.1,
            [164, 158, 141],
        ),
        (
            "木卫四",
            5,
            1882700.0,
            0.0074,
            16.689018,
            0.192,
            2410.3,
            [132, 151, 158],
        ),
    ];
    for (k, (n, parent, a, e, p, i, r, c)) in moons.into_iter().enumerate() {
        v.push(Body {
            name: n.into(),
            kind: "卫星",
            parent: Some(parent),
            orbit: orb(a / AU_KM, e, p, i, 0.0, 0.0, k as f64 * 47.0 + 60.0),
            spin: p,
            radius_km: r,
            color: c,
            tilt: 0.0,
            source: "NASA/JPL 平均尺寸与周期；轨道朝向、初相位、自转零相位为教学设定；忽略进动",
        });
    }
    for (k, (r, p, phase, c)) in [
        (5500.0, 160e6, 35.0, [224, 126, 205]),
        (7200.0, 205e6, 130.0, [126, 225, 190]),
        (10000.0, 280e6, 220.0, [143, 163, 255]),
        (12000.0, 340e6, 310.0, [255, 157, 127]),
    ]
    .into_iter()
    .enumerate()
    {
        v.push(Body {
            name: format!("示踪星 {}", ['A', 'B', 'C', 'D'][k]),
            kind: "教学示意对象",
            parent: None,
            orbit: orb(r * PC_AU, 0.0, p * YEAR, 0.0, 0.0, 0.0, phase),
            spin: 30.0,
            radius_km: 695700.0,
            color: c,
            tilt: 0.0,
            source: "虚拟恒星：半径、周期、初相位、尺寸和自转均为教学设定",
        });
    }
    // Retain the existing IDs (including the Galactic tracers) and append small bodies.
    // JPL sample element table: Halley J863/77 and Ceres/Pallas/Juno at MJD 55400.
    let ellipsoid_radius = |x: f64, y: f64, z: f64| (x * y * z).cbrt() / 2.0;
    let asteroid_epoch = 55_400.0 - 51_544.5;
    // Each row groups the elements (a, e, i, node, peri), epoch and mean anomaly,
    // then the physical display parameters.
    let small_bodies = [
        (
            "哈雷彗星", "彗星",
            (0.58597811 / (1.0 - 0.96714291), 0.96714291, 162.26269, 58.42008, 111.33249),
            (-5077.60468, 0.0),
            (2.2, 5.5, [156, 226, 245]),
        ),
        (
            "谷神星", "矮行星",
            (2.7653485, 0.07913825, 10.58682, 80.39320, 72.58981),
            (asteroid_epoch, 113.4104434),
            (9.074 / 24.0, 476.0, [215, 202, 176]),
        ),
        (
            "智神星", "小行星",
            (2.7721532, 0.23099956, 34.84090, 173.12950, 310.15094),
            (asteroid_epoch, 96.1482660),
            (7.813 / 24.0, ellipsoid_radius(582., 556., 500.), [189, 166, 221]),
        ),
        (
            "婚神星", "小行星",
            (2.6700912, 0.25498122, 12.98211, 169.91138, 248.10807),
            (asteroid_epoch, 32.0960832),
            (7.210 / 24.0, 117.0, [215, 155, 104]),
        ),
    ];
    for (name, kind, (a, e, inc, node, peri), (epoch, mean), (spin, radius_km, color)) in small_bodies {
        let period = YEAR * f64::powf(a, 1.5);
        let phase = (mean - 360.0 * epoch / period).rem_euclid(360.0);
        v.push(Body {
            name: name.into(),
            kind,
            parent: Some(0),
            orbit: orb(a, e, period, inc, node, peri, phase),
            spin,
            radius_km,
            color,
            tilt: 0.0,
            source: "JPL 小天体根数样表；NASA 尺寸与自转；固定根数，无摄动",
        });
    }
    v
}

pub fn distance_text(au: f64) -> String {
    if au.abs() >= 1000.0 * PC_AU {
        format!("{:.3} 千秒差距", au / (1000.0 * PC_AU))
    } else if au.abs() >= PC_AU {
        format!("{:.3} 秒差距", au / PC_AU)
    } else if au.abs() >= 0.1 {
        format!("{au:.5} AU")
    } else {
        format!("{:.1} km", au * AU_KM)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn geocentric_mars_has_true_retrograde_intervals() {
        let b = demo_bodies();
        let mut forward = false;
        let mut reverse = false;
        for day in (0..1826).step_by(2) {
            let s = relative(&b, 4, 3, day as f64);
            let angular = s.p.cross(s.v).2;
            forward |= angular > 0.;
            reverse |= angular < 0.;
            assert!(
                relative(&b, 4, 0, day as f64)
                    .p
                    .cross(relative(&b, 4, 0, day as f64).v)
                    .2
                    > 0.
            );
        }
        assert!(forward && reverse);
    }
    #[test]
    fn galaxy_translation_is_added_once_and_center_preset_is_zero() {
        let b = demo_bodies();
        for t in [0., 1e8 * YEAR] {
            assert_eq!(relative(&b, 0, GALAXY, t).p, b[0].orbit.state(t).p);
            assert_eq!(relative(&b, GALAXY, GALAXY, t).p, V3::default());
            assert!(
                (relative(&b, 9, 0, t).p - (b[3].orbit.state(t).p + b[9].orbit.state(t).p)).norm()
                    < 1e-15
            );
            assert!(
                (relative(&b, 9, 0, t).v - (b[3].orbit.state(t).v + b[9].orbit.state(t).v)).norm()
                    < 1e-15
            );
        }
    }
    #[test]
    fn every_origin_is_exactly_zero() {
        let b = demo_bodies();
        for i in 0..=b.len() {
            for t in [0., -1234., 8e10] {
                let s = relative(&b, i, i, t);
                assert_eq!(s.p, V3::default());
                assert_eq!(s.v, V3::default());
            }
        }
    }
    #[test]
    fn distances_and_composition_are_invariant() {
        let b = demo_bodies();
        for t in [-500., 0., 935.25] {
            for o in [0, 3, 9] {
                for i in 0..16 {
                    for j in 0..16 {
                        let a = relative(&b, i, o, t);
                        let c = relative(&b, j, o, t);
                        let direct = relative(&b, i, j, t);
                        assert!(((a.p - c.p) - direct.p).norm() < 1e-12);
                        assert!(((a.v - c.v) - direct.v).norm() < 1e-13);
                    }
                }
            }
        }
    }
    #[test]
    fn analytic_velocity_matches_derivative() {
        let b = demo_bodies();
        for i in 0..16 {
            let t = 73.25;
            let h = 1e-5;
            let fd = (relative(&b, i, 3, t + h).p - relative(&b, i, 3, t - h).p) * (0.5 / h);
            assert!((fd - relative(&b, i, 3, t).v).norm() < 2e-8, "{i}");
        }
    }
    #[test]
    fn local_moon_precision_survives_galaxy_epoch() {
        let b = demo_bodies();
        for t in [0., 1e6 * YEAR, 1e8 * YEAR] {
            let s = relative(&b, 9, 3, t);
            let local = b[9].orbit.state(t);
            assert_eq!(s.p, local.p);
            assert_eq!(s.v, local.v);
            assert!(s.p.norm() * AU_KM > 360000.);
        }
    }
    #[test]
    fn closed_ellipse_and_energy() {
        let o = demo_bodies()[1].orbit;
        let a = o.state(0.);
        let b = o.state(o.period);
        assert!((a.p - b.p).norm() < 1e-14);
        let mu = (TAU / o.period).powi(2) * o.a.powi(3);
        for k in 0..100 {
            let s = o.state(k as f64 / 100. * o.period);
            let energy = s.v.dot(s.v) / 2. - mu / s.p.norm();
            assert!((energy + mu / (2. * o.a)).abs() < 1e-15);
        }
    }
    #[test]
    fn reversible_and_spin_is_independent() {
        let b = demo_bodies();
        let t = 123.0;
        let angle = spin_angle(&b[9], t);
        for o in [0, 3, 9] {
            let s = relative(&b, 4, o, t);
            let again = relative(&b, 4, o, (t + 100.) - 100.);
            assert_eq!(s.p, again.p);
            assert_eq!(angle, spin_angle(&b[9], t));
        }
    }
}
