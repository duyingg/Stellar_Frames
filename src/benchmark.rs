use eframe::egui;
use reference_explorer::{model::*, trajectory::*};
use std::{
    fmt::Write,
    time::{Duration, Instant},
};

pub fn add_fixture(b: &mut Vec<Body>) {
    for i in 0..30_usize.saturating_sub(b.len()) {
        let mut body = b[4].clone();
        body.name = format!("测试天体 {}", i + 1);
        body.kind = "性能测试对象";
        body.orbit.a = 2. + i as f64 * 0.2;
        body.orbit.period = YEAR * body.orbit.a.powf(1.5);
        body.orbit.phase = i as f64;
        b.push(body);
    }
}
fn percentile(a: &[f64], q: f64) -> f64 {
    let mut a = a.to_vec();
    a.sort_by(f64::total_cmp);
    if a.is_empty() {
        0.
    } else {
        a[((a.len() - 1) as f64 * q).round() as usize]
    }
}
pub fn export_data() {
    let b = demo_bodies();
    let mut csv=String::from("id,name,category,parent,a_AU,e,period_days,inclination_deg,node_deg,peri_argument_deg,mean_anomaly_zero_deg,spin_days,radius_km,tilt_deg,source\n");
    for (i, body) in b.iter().enumerate() {
        let o = body.orbit;
        let _ = writeln!(
            csv,
            "{i},{},{},{},{:.12},{:.9},{:.9},{:.9},{:.9},{:.9},{:.9},{:.9},{:.6},{:.6},{}",
            body.name,
            body.kind,
            body.parent.map_or("银河模型中心", |id| name(&b, id)),
            o.a,
            o.e,
            o.period,
            o.inclination.to_degrees(),
            o.node.to_degrees(),
            o.peri.to_degrees(),
            o.phase.to_degrees(),
            body.spin,
            body.radius_km,
            body.tilt.to_degrees(),
            body.source
        );
    }
    std::fs::create_dir_all("data").ok();
    std::fs::write("data/bodies.csv", csv).expect("导出参数表失败");
}
pub fn numerical() {
    let mut b = demo_bodies();
    add_fixture(&mut b);
    let mut report = String::from(
        "# 数值与轨迹性能实测\n\n单位：毫秒；release 构建；30 对象，每条最多 8192 点。\n\n",
    );
    for origin in [0, 3, 9] {
        let key = Key {
            origin,
            spatial: false,
            time: 1234.,
            window: 20. * YEAR,
            objects: (0..30).collect(),
            budget: 8192,
            tolerance: 0.,
        };
        let mut ms = Vec::new();
        let mut count = 0;
        for _ in 0..10 {
            let start = Instant::now();
            count = 0;
            for id in 0..30 {
                count += std::hint::black_box(sample(&b, &key, id, 8192))
                    .points
                    .len();
            }
            ms.push(start.elapsed().as_secs_f64() * 1000.);
        }
        let _ = writeln!(
            report,
            "- 原点 {}：{} 点，冷计算 p50 {:.3} ms / p95 {:.3} ms",
            name(&b, origin),
            count,
            percentile(&ms, 0.5),
            percentile(&ms, 0.95)
        );
    }
    let mut worker = Worker::new(std::sync::Arc::new(b));
    let mut keys = Vec::new();
    for origin in [0, 3, 9] {
        let key = Key {
            origin,
            spatial: false,
            time: 1234.,
            window: 20. * YEAR,
            objects: (0..30).collect(),
            budget: 8192,
            tolerance: 0.,
        };
        keys.push(key.clone());
        let start = Instant::now();
        let (id, _) = worker.request(key);
        let mut first = None;
        loop {
            let batch = worker
                .results
                .recv_timeout(Duration::from_secs(5))
                .expect("轨迹计算超时");
            if batch.generation != id {
                continue;
            }
            let elapsed = start.elapsed().as_secs_f64() * 1000.;
            if first.is_none() {
                first = Some(elapsed);
            }
            if batch.complete {
                worker.remember(&batch);
                let _ = writeln!(
                    report,
                    "- 原点 {}：后台首次可用 {:.3} ms，精细完成 {:.3} ms",
                    origin,
                    first.unwrap(),
                    elapsed
                );
                break;
            }
        }
    }
    let mut hot = Vec::new();
    for _ in 0..10 {
        for key in &keys {
            let start = Instant::now();
            let (_, hit) = worker.request(key.clone());
            assert!(hit.is_some());
            std::hint::black_box(hit);
            hot.push(start.elapsed().as_secs_f64() * 1000.);
        }
    }
    let _=writeln!(report,"- 30 次热缓存切换（含结果复制）：p50 {:.3} ms / p95 {:.3} ms / 最大 {:.3} ms。此项不含下一帧呈现等待。",percentile(&hot,0.5),percentile(&hot,0.95),percentile(&hot,1.));
    std::fs::create_dir_all("reports").ok();
    std::fs::write("reports/numerical-benchmark.md", report).expect("写入数值基准报告失败");
}
pub struct Run {
    start: Instant,
    frames: Vec<f64>,
    cpu: Vec<f64>,
    adapter: String,
    latencies: Vec<f64>,
    busy_frames: usize,
    done: bool,
    last_latency: f64,
    max_points: usize,
}
impl Run {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let adapter = cc
            .wgpu_render_state
            .as_ref()
            .map(|s| format!("{:?}", s.adapter.get_info()))
            .unwrap_or_default();
        Self {
            start: Instant::now(),
            frames: Vec::new(),
            cpu: Vec::new(),
            adapter,
            latencies: Vec::new(),
            busy_frames: 0,
            done: false,
            last_latency: 0.,
            max_points: 0,
        }
    }
    pub fn frame(
        &mut self,
        dt: f64,
        cpu: f64,
        busy: bool,
        latency: f64,
        ctx: &egui::Context,
        points: usize,
    ) -> bool {
        if self.done {
            return true;
        }
        self.max_points = self.max_points.max(points);
        let elapsed = self.start.elapsed();
        if elapsed > Duration::from_secs(5) {
            self.frames.push(dt * 1000.);
            self.cpu.push(cpu * 1000.);
            if busy {
                self.busy_frames += 1;
            }
        }
        if latency != self.last_latency {
            self.last_latency = latency;
            self.latencies.push(latency);
        }
        if elapsed < Duration::from_secs(65) {
            return false;
        }
        let size = ctx.input(|i| i.screen_rect().size() * i.pixels_per_point);
        let text=format!("# 图形性能实测\n\n场景：30 对象，30 条轨迹，每条上限 8192 点；20 年窗口；正常正向播放；5 秒预热 + 60 秒记录。\n\nGPU：{}\n\n实际窗口像素：{:.0} × {:.0}\n\n记录帧数：{}\n\n帧间隔 p50 / p95 / p99：{:.3} / {:.3} / {:.3} ms\n\n平均帧率：{:.2} FPS\n\n应用 update CPU p50 / p95 / p99：{:.3} / {:.3} / {:.3} ms\n\n轨迹后台工作帧数：{}\n\n说明：帧间隔包含窗口调度与呈现，CPU 时间只覆盖应用 update；没有单独测 GPU 时间。该模式不声称覆盖所有交互性能用例。\n",self.adapter,size.x,size.y,self.frames.len(),percentile(&self.frames,0.5),percentile(&self.frames,0.95),percentile(&self.frames,0.99),1000.*self.frames.len() as f64/self.frames.iter().sum::<f64>(),percentile(&self.cpu,0.5),percentile(&self.cpu,0.95),percentile(&self.cpu,0.99),self.busy_frames);
        std::fs::create_dir_all("reports").ok();
        let text=format!("{text}\n实际峰值采样点数：{}。本压力模式保留全部运动频率，不忽略屏幕以下的局部运动。\n",self.max_points);
        std::fs::write("reports/graphics-benchmark.md", text).ok();
        self.done = true;
        true
    }
}
