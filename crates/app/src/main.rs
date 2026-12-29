#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use eframe::egui_wgpu::{WgpuConfiguration, WgpuSetup, WgpuSetupCreateNew};

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_title("Quiet Loader")
            .with_icon(quiet_loader::ui::logo())
            .with_transparent(true) // glass.rs adds the blur
            .with_decorations(false) // ui/window.rs draws the buttons and handles moving
            .with_inner_size([880.0, 600.0])
            .with_min_inner_size([720.0, 460.0]),
        wgpu_options: see_through_directx(),
        ..Default::default()
    };
    eframe::run_native("Quiet Loader", options, Box::new(|cc| Ok(Box::new(quiet_loader::app::App::new(cc)))))
}

/// DirectX 12 drawing through DirectComposition, the only setup here that keeps the window's
/// transparency. OpenGL on AMD cards ignores it and shows black.
fn see_through_directx() -> WgpuConfiguration {
    let mut setup = WgpuSetupCreateNew::without_display_handle();
    setup.instance_descriptor.backends = wgpu::Backends::DX12;
    setup.instance_descriptor.backend_options.dx12.presentation_system = wgpu::Dx12SwapchainKind::DxgiFromVisual;
    // The default reserves memory for heavy 3D scenes, which this window never draws.
    let default = setup.device_descriptor.clone();
    setup.device_descriptor = std::sync::Arc::new(move |adapter| wgpu::DeviceDescriptor {
        memory_hints: wgpu::MemoryHints::MemoryUsage,
        ..default(adapter)
    });
    WgpuConfiguration { wgpu_setup: WgpuSetup::CreateNew(setup), ..Default::default() }
}
