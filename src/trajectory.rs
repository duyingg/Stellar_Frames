use crate::model::*;
use std::collections::VecDeque;
use std::sync::{
    atomic::{AtomicU64, Ordering},
    mpsc::{self, Receiver, SyncSender},
    Arc, Mutex,
};
use std::thread;
use std::time::{Duration, Instant};

#[derive(Clone, Debug, PartialEq)]
pub struct Key {
    pub origin: usize,
    pub spatial: bool,
    pub time: f64,
    pub window: f64,
    pub objects: Vec<usize>,
    pub budget: usize,
    /// Maximum allowed unresolved displacement, in AU. Zero keeps all periods.
    pub tolerance: f64,
}
impl Key {
    pub fn sample_time(&self, index: usize, count: usize) -> f64 {
        if count <= 1 || index + 1 >= count {
            return self.time;
        }
        (-self.window).mul_add(1. - index as f64 / (count - 1) as f64, self.time)
    }
    pub fn compatible(&self, other: &Self) -> bool {
        self.origin == other.origin
            && self.spatial == other.spatial
            && self.window == other.window
            && self.objects == other.objects
            && self.budget == other.budget
            && other.tolerance >= self.tolerance * 0.75
    }
    pub fn visible_range(&self, time: f64, count: usize) -> std::ops::Range<usize> {
        if count <= 1 {
            return 0..count;
        }
        let lower = time - self.window;
        let search = |bound: f64, inclusive: bool| {
            let (mut lo, mut hi) = (0, count);
            while lo < hi {
                let mid = (lo + hi) / 2;
                let t = self.sample_time(mid, count);
                if t < bound || inclusive && t == bound {
                    lo = mid + 1;
                } else {
                    hi = mid;
                }
            }
            lo
        };
        search(lower, true)..search(time, false)
    }
}
#[derive(Clone)]
pub struct Track {
    pub id: usize,
    pub points: Arc<[V3]>,
    pub bounds_min: V3,
    pub bounds_max: V3,
    pub limited: bool,
    pub connectable: bool,
    pub safe_step: f64,
    pub recommended_window: f64,
    pub evaluator: Arc<RelativePosition>,
    /// A recent, densely sampled suffix when the full window cannot be joined safely.
    pub recent: Option<(f64, Arc<Track>)>,
}
#[derive(Clone)]
pub struct Batch {
    pub generation: u64,
    pub key: Key,
    pub tracks: Vec<Track>,
    pub complete: bool,
    pub elapsed: Duration,
}
struct Job {
    generation: u64,
    key: Key,
}
pub struct Worker {
    pending: Arc<Mutex<Option<Job>>>,
    generation: Arc<AtomicU64>,
    wake: SyncSender<()>,
    pub results: Receiver<Batch>,
    cache: VecDeque<Batch>,
}
pub fn sample(bodies: &[Body], key: &Key, id: usize, budget: usize) -> Track {
    sample_cancel(bodies, key, id, budget, || false).unwrap()
}
/// Only a direct parent/child pair is guaranteed to have a single closed period.
/// General relative trajectories are not forced into a false closing segment.
pub fn closed_orbit(bodies: &[Body], id: usize, origin: usize) -> Option<(Key, Track)> {
    if id == origin {
        return None;
    }
    let body = bodies.get(id)?;
    let period = if body.parent.unwrap_or(GALAXY) == origin {
        body.orbit.period
    } else if bodies.get(origin).is_some_and(|b| b.parent == Some(id)) {
        bodies[origin].orbit.period
    } else {
        return None;
    };
    let key = Key {
        origin,
        spatial: false,
        time: period,
        window: period,
        objects: vec![id],
        budget: 2049,
        tolerance: 0.,
    };
    let mut track = sample(bodies, &key, id, 2049);
    let mut points: Vec<_> = (0..2049)
        .map(|i| track.evaluator.position(key.sample_time(i, 2049)))
        .collect();
    // Analytically periodic pair: share the identical endpoint, avoiding a seam.
    points[2048] = points[0];
    track.bounds_min = V3(f64::INFINITY, f64::INFINITY, f64::INFINITY);
    track.bounds_max = V3(f64::NEG_INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY);
    for p in &points {
        track.bounds_min = V3(
            track.bounds_min.0.min(p.0),
            track.bounds_min.1.min(p.1),
            track.bounds_min.2.min(p.2),
        );
        track.bounds_max = V3(
            track.bounds_max.0.max(p.0),
            track.bounds_max.1.max(p.1),
            track.bounds_max.2.max(p.2),
        );
    }
    track.points = points.into();
    Some((key, track))
}
fn sample_cancel(
    bodies: &[Body],
    key: &Key,
    id: usize,
    budget: usize,
    cancelled: impl Fn() -> bool,
) -> Option<Track> {
    let plan = Arc::new(if key.spatial {
        RelativePosition::galactic(bodies, id, key.origin, key.time)
    } else {
        RelativePosition::new(bodies, id, key.origin)
    });
    let period = plan.visible_period(key.tolerance);
    let mut track = sample_layer(plan.clone(), key, id, budget, period, &cancelled)?;
    if !track.connectable {
        // Preserve the explicitly selected span as sparse context but always
        // reserve a continuous recent path, without inventing older revolutions.
        let detail_budget = budget.clamp(128, 2048);
        let window = (period * (detail_budget - 1) as f64 / 64.).min(key.window);
        let detail_key = Key {
            window,
            ..key.clone()
        };
        let recent = sample_layer(plan, &detail_key, id, detail_budget, period, &cancelled)?;
        track.recent = Some((window, Arc::new(recent)));
    }
    Some(track)
}
fn sample_layer(
    plan: Arc<RelativePosition>,
    key: &Key,
    id: usize,
    budget: usize,
    period: f64,
    cancelled: impl Fn() -> bool,
) -> Option<Track> {
    let desired = if period.is_finite() {
        ((key.window / period * 64.0).ceil() as usize).saturating_add(1)
    } else {
        2
    };
    let n = if plan.is_stationary() {
        1
    } else {
        desired.max(128).min(budget.max(2))
    };
    let mut points = Vec::with_capacity(n);
    for k in 0..n {
        if k % 128 == 0 && cancelled() {
            return None;
        }
        points.push(plan.position(key.sample_time(k, n)));
    }
    let mut bounds_min = V3(f64::INFINITY, f64::INFINITY, f64::INFINITY);
    let mut bounds_max = V3(f64::NEG_INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY);
    for p in &points {
        bounds_min = V3(
            bounds_min.0.min(p.0),
            bounds_min.1.min(p.1),
            bounds_min.2.min(p.2),
        );
        bounds_max = V3(
            bounds_max.0.max(p.0),
            bounds_max.1.max(p.1),
            bounds_max.2.max(p.2),
        );
    }
    Some(Track {
        id,
        points: points.into(),
        bounds_min,
        bounds_max,
        limited: desired > budget,
        connectable: n == 1 || key.window / (n - 1) as f64 <= period / 16.,
        safe_step: period / 16.,
        recommended_window: (period / 64. * budget.saturating_sub(1) as f64).min(key.window),
        evaluator: plan,
        recent: None,
    })
}
impl Worker {
    pub fn new(bodies: Arc<Vec<Body>>) -> Self {
        let pending = Arc::new(Mutex::new(None::<Job>));
        let generation = Arc::new(AtomicU64::new(0));
        let (wake, wr) = mpsc::sync_channel(1);
        let (tx, results) = mpsc::sync_channel(2);
        let p = pending.clone();
        let g = generation.clone();
        thread::Builder::new()
            .name("history-sampler".into())
            .spawn(move || {
                'jobs: while wr.recv().is_ok() {
                    while wr.try_recv().is_ok() {}
                    let Some(job) = p.lock().unwrap().take() else {
                        continue;
                    };
                    let start = Instant::now();
                    for (budget, complete) in [(256, false), (job.key.budget, true)] {
                        let mut tracks = Vec::new();
                        for &id in &job.key.objects {
                            if g.load(Ordering::Relaxed) != job.generation {
                                break;
                            }
                            let Some(track) = sample_cancel(&bodies, &job.key, id, budget, || {
                                g.load(Ordering::Relaxed) != job.generation
                            }) else {
                                break;
                            };
                            tracks.push(track);
                        }
                        if g.load(Ordering::Relaxed) != job.generation {
                            break;
                        }
                        let mut result = Batch {
                            generation: job.generation,
                            key: job.key.clone(),
                            tracks,
                            complete,
                            elapsed: start.elapsed(),
                        };
                        loop {
                            if g.load(Ordering::Relaxed) != job.generation {
                                continue 'jobs;
                            }
                            match tx.try_send(result) {
                                Ok(()) => break,
                                Err(mpsc::TrySendError::Full(batch)) => {
                                    result = batch;
                                    thread::park_timeout(Duration::from_millis(2));
                                }
                                Err(mpsc::TrySendError::Disconnected(_)) => return,
                            }
                        }
                    }
                }
            })
            .expect("后台采样线程创建失败");
        Self {
            pending,
            generation,
            wake,
            results,
            cache: VecDeque::new(),
        }
    }
    pub fn request(&mut self, key: Key) -> (u64, Option<Batch>) {
        let id = self.generation.fetch_add(1, Ordering::Relaxed) + 1;
        *self.pending.lock().unwrap() = None;
        if key.objects.is_empty() {
            return (
                id,
                Some(Batch {
                    generation: id,
                    key,
                    tracks: Vec::new(),
                    complete: true,
                    elapsed: Duration::ZERO,
                }),
            );
        }
        if let Some(hit) = self
            .cache
            .iter()
            .find(|b| b.key.time == key.time && b.key.compatible(&key))
        {
            let mut b = hit.clone();
            b.generation = id;
            return (id, Some(b));
        }
        *self.pending.lock().unwrap() = Some(Job {
            generation: id,
            key,
        });
        let _ = self.wake.try_send(());
        (id, None)
    }
    pub fn cancel(&mut self) -> u64 {
        let id = self.generation.fetch_add(1, Ordering::Relaxed) + 1;
        *self.pending.lock().unwrap() = None;
        id
    }
    pub fn remember(&mut self, b: &Batch) {
        if b.complete {
            self.cache.retain(|old| old.key != b.key);
            self.cache.push_front(b.clone());
            self.cache.truncate(8);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn an_obsolete_track_cancels_between_small_chunks() {
        let bodies = demo_bodies();
        let key = Key {
            origin: 3,
            spatial: false,
            time: 0.,
            window: 20. * YEAR,
            objects: vec![9],
            budget: 8192,
            tolerance: 0.,
        };
        let checks = std::cell::Cell::new(0);
        let result = sample_cancel(&bodies, &key, 9, 8192, || {
            checks.set(checks.get() + 1);
            checks.get() >= 3
        });
        assert!(result.is_none());
        assert_eq!(checks.get(), 3);
    }
    #[test]
    fn history_uses_origin_at_every_sample() {
        let b = demo_bodies();
        let key = Key {
            origin: 3,
            spatial: false,
            time: 700.,
            window: 365.,
            objects: vec![3, 4],
            budget: 8192,
            tolerance: 0.,
        };
        let tr = sample(&b, &key, 4, 8192);
        for (k, p) in tr.points.iter().enumerate() {
            let t = key.time - key.window + key.window * k as f64 / (tr.points.len() - 1) as f64;
            assert!((*p - relative(&b, 4, 3, t).p).norm() < 1e-12);
        }
        assert!(sample(&b, &key, 3, 8192)
            .points
            .iter()
            .all(|p| p.norm() == 0.));
    }
    #[test]
    fn budget_limit_is_explicit() {
        let b = demo_bodies();
        let k = Key {
            origin: 9,
            spatial: false,
            time: 0.,
            window: 20. * YEAR,
            objects: vec![10],
            budget: 8192,
            tolerance: 0.,
        };
        let tr = sample(&b, &k, 10, k.budget);
        assert!(tr.limited);
        assert_eq!(tr.points.len(), 8192);
    }
    #[test]
    fn latest_request_wins() {
        let b = Arc::new(demo_bodies());
        let mut w = Worker::new(b);
        let mut k = Key {
            origin: 0,
            spatial: false,
            time: 0.,
            window: YEAR,
            objects: (0..20).collect(),
            budget: 8192,
            tolerance: 0.,
        };
        let mut last = 0;
        for o in [0, 3, 9, 4, 3] {
            k.origin = o;
            last = w.request(k.clone()).0;
        }
        let until = Instant::now() + Duration::from_secs(5);
        let mut done = false;
        while Instant::now() < until {
            if let Ok(batch) = w.results.recv_timeout(Duration::from_millis(100)) {
                if batch.generation == last && batch.complete {
                    assert_eq!(batch.key.origin, 3);
                    done = true;
                    break;
                }
            }
        }
        assert!(done);
    }
}
