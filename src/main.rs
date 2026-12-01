#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod app;
mod benchmark;
mod body_info;
mod branding;
mod textures;
mod view;

fn main() -> eframe::Result {
    if std::env::args().any(|s| s == "--export-data") {
        benchmark::export_data();
        return Ok(());
    }
    if std::env::args().any(|s| s == "--numerical-benchmark") {
        benchmark::numerical();
        return Ok(());
    }
    let mut options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_icon(branding::icon(256))
            .with_inner_size([1600., 960.])
            .with_min_inner_size([1060., 700.]),
        renderer: eframe::Renderer::Wgpu,
        vsync: true,
        ..Default::default()
    };
    if std::env::args().any(|s| s == "--benchmark") {
        options.viewport = options.viewport.with_inner_size([1920., 1080.]);
    }
    if std::env::var_os("WGPU_BACKEND").is_none() {
        if let eframe::egui_wgpu::WgpuSetup::CreateNew(setup) = &mut options.wgpu_options.wgpu_setup
        {
            setup.native_adapter_selector = Some(std::sync::Arc::new(|adapters, surface| {
                adapters
                    .iter()
                    .filter(|a| surface.is_none_or(|s| a.is_surface_supported(s)))
                    .max_by_key(|a| {
                        let info = a.get_info();
                        let gpu = match info.device_type {
                            eframe::wgpu::DeviceType::DiscreteGpu => 3,
                            eframe::wgpu::DeviceType::IntegratedGpu => 2,
                            _ => 1,
                        };
                        let preferred = if cfg!(target_os = "macos") {
                            eframe::wgpu::Backend::Metal
                        } else {
                            eframe::wgpu::Backend::Dx12
                        };
                        ((info.backend == preferred) as u8, gpu)
                    })
                    .cloned()
                    .ok_or_else(|| "没有支持当前窗口的图形设备，请检查系统图形驱动".into())
            }));
        }
    }
    // D3D12 first on Windows; Vulkan can be requested with WGPU_BACKEND=vulkan.
    eframe::run_native(
        concat!(
            "星心说 · stellar frames ",
            env!("CARGO_PKG_VERSION"),
        ),
        options,
        Box::new(|cc| Ok(Box::new(app::Explorer::new(cc)))),
    )
}
