use reference_explorer::{model::*, trajectory::*};
use std::{sync::Arc, time::Duration};

#[test]
fn culling_bounds_contain_every_sample_including_degenerate_origin() {
    let bodies = demo_bodies();
    for origin in [0, 3, 9, GALAXY] {
        let key = Key {
            origin,
            spatial: false,
            time: -1234.5,
            window: 5. * YEAR,
            objects: (0..20).collect(),
            budget: 1024,
            tolerance: 0.,
        };
        for id in 0..20 {
            let track = sample(&bodies, &key, id, 1024);
            for p in track.points.iter() {
                assert!(p.0 >= track.bounds_min.0 && p.0 <= track.bounds_max.0);
                assert!(p.1 >= track.bounds_min.1 && p.1 <= track.bounds_max.1);
                assert!(p.2 >= track.bounds_min.2 && p.2 <= track.bounds_max.2);
            }
        }
    }
}

#[test]
fn hot_cache_shares_immutable_points_without_copying_or_changing_results() {
    let mut worker = Worker::new(Arc::new(demo_bodies()));
    let key = Key {
        origin: 9,
        spatial: false,
        time: 123.,
        window: 5. * YEAR,
        objects: (0..20).collect(),
        budget: 8192,
        tolerance: 0.,
    };
    let (generation, _) = worker.request(key.clone());
    let final_batch = loop {
        let batch = worker.results.recv_timeout(Duration::from_secs(5)).unwrap();
        if batch.generation == generation && batch.complete {
            break batch;
        }
    };
    worker.remember(&final_batch);
    let (new_generation, hit) = worker.request(key);
    let hit = hit.unwrap();
    assert!(new_generation > generation);
    for (a, b) in hit.tracks.iter().zip(final_batch.tracks.iter()) {
        assert!(Arc::ptr_eq(&a.points, &b.points));
        assert_eq!(a.bounds_min, b.bounds_min);
        assert_eq!(a.bounds_max, b.bounds_max);
    }
}
