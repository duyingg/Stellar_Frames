use reference_explorer::{model::*, trajectory::*};

#[test]
fn direct_parent_orbits_are_dense_closed_and_match_the_model() {
    let bodies = demo_bodies();
    for (id, body) in bodies.iter().enumerate() {
        let origin = body.parent.unwrap_or(GALAXY);
        let (key, track) = closed_orbit(&bodies, id, origin).unwrap();
        assert_eq!(track.points.len(), 2049);
        assert_eq!(track.points.first(), track.points.last());
        assert_eq!(key.window, body.orbit.period);
        for k in [0, 512, 1024, 1536] {
            let expected = relative(&bodies, id, origin, key.sample_time(k, 2049)).p;
            assert!((track.points[k] - expected).norm() < 1e-13 * expected.norm().max(1.));
        }
    }
}

#[test]
fn reverse_parent_orbits_close_but_composite_paths_are_not_forced_closed() {
    let bodies = demo_bodies();
    let (_, earth_from_moon) = closed_orbit(&bodies, 3, 9).unwrap();
    assert_eq!(
        earth_from_moon.points.first(),
        earth_from_moon.points.last()
    );
    assert!(closed_orbit(&bodies, 4, 3).is_none());
    assert!(closed_orbit(&bodies, 9, 0).is_none());
    assert!(closed_orbit(&bodies, 3, 3).is_none());
}
