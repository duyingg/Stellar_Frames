use super::*;
use reference_explorer::trajectory::Track;
use std::{collections::HashMap, sync::Arc};

const CHUNK: usize = 128;
#[derive(PartialEq, Eq)]
struct ProjectionKey {
    yaw: u64,
    pitch: u64,
    zoom: u64,
    perspective: bool,
    pan: [u64; 3],
    target: [u64; 3],
    rect: [u32; 4],
    selected: bool,
    color: [u8; 4],
}
pub(super) struct Chunk {
    pub start: usize,
    pub end: usize,
    pub mesh: Arc<egui::Mesh>,
}
pub(super) struct CachedHistory {
    points: Arc<[V3]>,
    projection: ProjectionKey,
    pub positions: Vec<Pos2>,
    pub chunks: Vec<Chunk>,
    pub cloud: Vec<usize>,
}
#[derive(Default)]
pub struct HistoryCache {
    entries: HashMap<(usize, bool), CachedHistory>,
}
impl HistoryCache {
    pub fn clear(&mut self) {
        self.entries.clear();
    }
    pub(super) fn projected(
        &mut self,
        track: &Track,
        cam: &Camera,
        rect: Rect,
        target: V3,
        selected: bool,
        c: Color32,
    ) -> &CachedHistory {
        let key = ProjectionKey {
            yaw: cam.yaw.to_bits(),
            pitch: cam.pitch.to_bits(),
            zoom: cam.zoom.to_bits(),
            perspective: cam.perspective,
            pan: [
                cam.pan.0.to_bits(),
                cam.pan.1.to_bits(),
                cam.pan.2.to_bits(),
            ],
            target: [target.0.to_bits(), target.1.to_bits(), target.2.to_bits()],
            rect: [
                rect.left().to_bits(),
                rect.top().to_bits(),
                rect.right().to_bits(),
                rect.bottom().to_bits(),
            ],
            selected,
            color: c.to_array(),
        };
        let slot = (track.id, track.connectable);
        let rebuild = self
            .entries
            .get(&slot)
            .is_none_or(|old| !Arc::ptr_eq(&old.points, &track.points) || old.projection != key);
        if rebuild {
            let projector = cam.projector(rect);
            let positions: Vec<_> = track
                .points
                .iter()
                .map(|p| projector.project(*p - target))
                .collect();
            let mut chunks = Vec::new();
            let mut cloud = Vec::new();
            if track.connectable {
                for start in (0..positions.len().saturating_sub(1)).step_by(CHUNK) {
                    let end = (start + CHUNK).min(positions.len() - 1);
                    let mut mesh = StrokeMesh::default();
                    let mut previous = positions[start];
                    for (i, &pos) in positions.iter().enumerate().take(end + 1).skip(start + 1) {
                        if previous.distance(pos) < 0.45 && i != end {
                            continue;
                        }
                        mesh.line(
                            rect,
                            previous,
                            pos,
                            if selected { 2.35 } else { 1.45 },
                            alpha(
                                c,
                                (35. + 185. * i as f32 / (positions.len() - 1) as f32) as u8,
                            ),
                        );
                        previous = pos;
                    }
                    chunks.push(Chunk {
                        start,
                        end,
                        mesh: Arc::new(mesh.mesh),
                    });
                }
            } else {
                let stride = (positions.len() / 768).max(1);
                let mut cells = HashMap::<(i32, i32), Pos2>::new();
                for i in (0..positions.len()).step_by(stride) {
                    let pos = positions[i];
                    if !rect.contains(pos) {
                        continue;
                    }
                    let cell = ((pos.x / 4.).floor() as i32, (pos.y / 4.).floor() as i32);
                    let crowded = cells.contains_key(&cell)
                        || (-1..=1).any(|dx| {
                            (-1..=1).any(|dy| {
                                cells
                                    .get(&(cell.0 + dx, cell.1 + dy))
                                    .is_some_and(|old| old.distance(pos) < 4.)
                            })
                        });
                    if !crowded {
                        cells.insert(cell, pos);
                        cloud.push(i);
                    }
                }
            }
            self.entries.insert(
                slot,
                CachedHistory {
                    points: track.points.clone(),
                    projection: key,
                    positions,
                    chunks,
                    cloud,
                },
            );
        }
        &self.entries[&slot]
    }
}

pub(super) fn draw_partial(
    p: &egui::Painter,
    rect: Rect,
    vertices: impl Iterator<Item = (f64, Pos2)>,
    safe_step: f64,
    window: f64,
    shift: f64,
    selected: bool,
    c: Color32,
) {
    let mut previous = None::<Pos2>;
    let mut source_time = None::<f64>;
    let mut strokes = StrokeMesh::default();
    let vertices: Vec<_> = vertices.collect();
    for (index, (t, pos)) in vertices.iter().copied().enumerate() {
        let continuous = source_time.is_none_or(|old| (t - old).abs() <= safe_step * (1. + 1e-10));
        source_time = Some(t);
        if !continuous {
            previous = None;
        }
        if let Some(old) = previous {
            if pos.distance(old) < 0.45 && index + 1 < vertices.len() {
                continue;
            }
            // Match the cached chunks' palette. It remains monotonic in historical
            // time, including during reverse playback. Boundaries remain live.
            let fraction = ((t - shift) / window).clamp(0., 1.) as f32;
            strokes.line(
                rect,
                old,
                pos,
                if selected { 2.35 } else { 1.45 },
                alpha(c, (35. + 185. * fraction) as u8),
            );
        }
        previous = Some(pos);
    }
    strokes.paint(p);
}

/// Evaluate missing temporal intervals, rather than bridging them by a straight
/// line or leaving a hole when playback outruns the background sampler.
pub(super) fn current_gap(
    track: &Track,
    projector: Projector,
    target: V3,
    now: f64,
    window: f64,
    from: f64,
    to: f64,
) -> Vec<(f64, Pos2)> {
    if to < from {
        return Vec::new();
    }
    let source_step = window / (track.points.len().saturating_sub(1).max(1)) as f64;
    let count = ((to - from) / source_step).ceil().max(1.) as usize;
    let count = count.min(if track.connectable {
        track.points.len().max(2)
    } else {
        512
    });
    (0..=count)
        .map(|i| {
            let offset = if i == count {
                to
            } else {
                (to - from).mul_add(i as f64 / count as f64, from)
            };
            let time = if offset == window {
                now
            } else {
                offset - window + now
            };
            (
                offset,
                projector.project(track.evaluator.position(time) - target),
            )
        })
        .collect()
}
