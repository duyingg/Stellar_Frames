use reference_explorer::{model::*, trajectory::*};

#[test]
fn halley_retrograde_orbit_matches_markers_through_perihelion() {
    let bodies = demo_bodies();
    let id = bodies.iter().position(|b| b.name == "哈雷彗星").unwrap();
    let orbit = bodies[id].orbit;
    let perihelion = -5077.60468;
    let at_perihelion = relative(&bodies, id, 0, perihelion);
    assert!((at_perihelion.p.norm() - 0.58597811).abs() < 1e-8);
    assert!(at_perihelion.p.cross(at_perihelion.v).2 < 0.);
    let evaluator = RelativePosition::new(&bodies, id, 0);
    for hours in -200..=200 {
        let time = perihelion + f64::from(hours) / 24.;
        let position = evaluator.position(time);
        let state = relative(&bodies, id, 0, time);
        assert!((position - state.p).norm() < 1e-12);
        let step = 0.001;
        let derivative = (orbit.state(time + step).p - orbit.state(time - step).p)
            * (0.5 / step);
        assert!((derivative - state.v).norm() < 1e-8);
    }

    let history = key(0, perihelion + orbit.period / 2., orbit.period);
    let track = sample(&bodies, &history, id, 16_384);
    assert!(track.connectable);
    assert!(track.recent.is_none());
    assert!((track.points[0] - *track.points.last().unwrap()).norm() < 1e-10);
    assert!((track.points[0].norm() - 35.08).abs() < 0.02);
}

#[test]
fn main_belt_bodies_preserve_their_jpl_epoch_phase_and_catalog_groups() {
    let bodies = demo_bodies();
    for (name, category, expected_mean) in [
        ("谷神星", "矮行星", 113.4104434),
        ("智神星", "小行星", 96.1482660),
        ("婚神星", "小行星", 32.0960832),
    ] {
        let body = bodies.iter().find(|b| b.name == name).unwrap();
        assert_eq!(body.kind, category);
        assert_eq!(body.parent, Some(0));
        let orbit = body.orbit;
        let mean = (orbit.phase.to_degrees() + 360. * 3855.5 / orbit.period).rem_euclid(360.);
        assert!((mean - expected_mean).abs() < 1e-9);
    }
}

#[test]
fn spatial_tracks_keep_solar_drift_and_align_with_the_moving_camera() {
    let bodies = demo_bodies();
    let now = 2e6 * YEAR + 15.;
    let mut k = key(3, now, 30.);
    k.spatial = true;
    let sun = sample(&bodies, &k, 0, 8192);
    let earth = sample(&bodies, &k, 3, 8192);
    assert!(
        sun.points[0].2.abs() > 0.1,
        "Galactic displacement must include vertical motion"
    );
    assert!(sun.points[0].norm() > 1.);
    let camera = RelativePosition::galactic(&bodies, 3, k.origin, k.time);
    for t in [now - 30., now, now + 5.] {
        let relative = earth.evaluator.position(t) - sun.evaluator.position(t);
        assert!(
            (relative - reference_explorer::model::relative(&bodies, 3, 0, t).p).norm() < 1e-12
        );
        assert!(
            (sun.evaluator.position(t)
                - camera.position(t)
                - RelativePosition::galactic_relative(&bodies, 0, 3, t))
            .norm()
                < 1e-12
        );
    }
    let local = sample(&bodies, &key(0, now, 30.), 0, 8192);
    assert_eq!(local.points.len(), 1);
}

#[test]
fn very_long_span_keeps_a_continuous_recent_suffix_without_inventing_old_segments() {
    let b = demo_bodies();
    let k = key(3, 50., 1e8 * YEAR);
    let t = sample(&b, &k, 9, 16384);
    assert!(!t.connectable);
    let (window, recent) = t.recent.expect("detail suffix");
    assert!(window > 10. && window < k.window);
    assert!(recent.connectable && recent.points.len() >= 128 && recent.points.len() <= 2048);
    let end = recent.points.last().unwrap();
    assert!((*end - relative(&b, 9, 3, 50.).p).norm() < 1e-12);
    assert!((recent.points[0] - relative(&b, 9, 3, 50. - window).p).norm() < 1e-12);
}

#[test]
fn galactic_basis_matches_center_direction_and_keeps_handedness() {
    let x = galactic_to_ecliptic(V3(1., 0., 0.));
    let y = galactic_to_ecliptic(V3(0., 1., 0.));
    let z = galactic_to_ecliptic(V3(0., 0., 1.));
    let center = V3(-x.0, -x.1, -x.2);
    let lon = center.1.atan2(center.0).to_degrees().rem_euclid(360.);
    let lat = center.2.asin().to_degrees();
    assert!((lon - 266.8).abs() < 0.15 && (lat + 5.6).abs() < 0.15);
    assert!((x.cross(y) - z).norm() < 1e-12);
}

#[test]
fn actual_history_covers_an_outer_period_without_falsely_closing_geocentric_mars() {
    let bodies = demo_bodies();
    for id in [7, 8] {
        let k = key(0, 147., bodies[id].orbit.period);
        let t = sample(&bodies, &k, id, 8192);
        assert!(t.connectable);
        assert!((t.points[0] - *t.points.last().unwrap()).norm() < 1e-10);
        assert!((t.points[t.points.len() / 2] - t.points[0]).norm() > 20.);
    }
    let k = key(3, 147., 5. * YEAR);
    let mars = sample(&bodies, &k, 4, 8192);
    assert!((mars.points[0] - *mars.points.last().unwrap()).norm() > 0.05);
}

fn key(origin: usize, time: f64, window: f64) -> Key {
    Key {
        origin,
        spatial: false,
        time,
        window,
        objects: (0..20).collect(),
        budget: 8192,
        tolerance: 0.,
    }
}

#[test]
fn prepared_position_matches_independent_position_velocity_model() {
    let b = demo_bodies();
    for origin in [0, 3, 9, GALAXY] {
        for id in 0..20 {
            let plan = RelativePosition::new(&b, id, origin);
            for t in [-1234.125, 0., 3. * YEAR, 1e8 * YEAR] {
                let expected = relative(&b, id, origin, t).p;
                let tolerance = expected.norm().max(1e-6) * 2e-14;
                assert!(
                    (plan.position(t) - expected).norm() <= tolerance,
                    "object={id}, origin={origin}, t={t}"
                );
            }
        }
    }
}

#[test]
fn long_window_does_not_round_away_current_endpoint() {
    let b = demo_bodies();
    let k = key(3, 1234.567891234, 1e8 * YEAR);
    let tr = sample(&b, &k, 9, 8192);
    assert_eq!(k.sample_time(tr.points.len() - 1, tr.points.len()), k.time);
    assert!((*tr.points.last().unwrap() - relative(&b, 9, 3, k.time).p).norm() < 1e-16);
    let stationary = sample(&b, &k, 3, 8192);
    assert_eq!(stationary.points.len(), 1);
    assert_eq!(stationary.points[0], V3::default());
}

#[test]
fn severe_temporal_aliasing_is_not_drawn_as_a_continuous_curve() {
    let b = demo_bodies();
    let k = key(4, 0., 20. * YEAR);
    let tr = sample(&b, &k, 10, 8192);
    assert!(tr.limited);
    assert!(!tr.connectable);
    assert!(tr.recommended_window < 50.);
    let corrected = Key {
        window: tr.recommended_window,
        ..k
    };
    let good = sample(&b, &corrected, 10, 8192);
    assert!(good.connectable);
    assert!(!good.limited);
}

#[test]
fn minor_budget_limit_can_keep_safe_curves_without_aliasing() {
    let b = demo_bodies();
    let k = key(3, 0., 20. * YEAR);
    let tr = sample(&b, &k, 9, 8192);
    assert!(tr.limited);
    assert!(tr.connectable);
}

#[test]
fn invisible_local_periods_do_not_destroy_galaxy_scale_curves() {
    let b = demo_bodies();
    let mut k = key(3, 2e6 * YEAR, 1e8 * YEAR);
    assert!(!sample(&b, &k, 16, 8192).connectable);
    k.tolerance = 500_000.;
    let tr = sample(&b, &k, 16, 8192);
    assert!(tr.connectable);
    assert!(!tr.limited);
    for (i, p) in tr.points.iter().enumerate() {
        let expected = relative(&b, 16, 3, k.sample_time(i, tr.points.len())).p;
        assert!((*p - expected).norm() < expected.norm() * 2e-14);
    }
}

#[test]
fn forward_and_reverse_windows_never_include_future_or_expired_points() {
    let k = key(3, 100., 30.);
    for time in [-100., 70., 85., 100., 115., 130., 200.] {
        let range = k.visible_range(time, 1024);
        for i in 0..1024 {
            let t = k.sample_time(i, 1024);
            assert_eq!(range.contains(&i), t > time - k.window && t < time);
        }
    }
}

#[test]
fn finer_zoom_requires_finer_sampling_but_coarser_zoom_can_reuse_results() {
    let mut k = key(3, 0., YEAR);
    k.tolerance = 100.;
    let finer = Key {
        tolerance: 10.,
        ..k.clone()
    };
    assert!(!k.compatible(&finer));
    assert!(finer.compatible(&k));
}
