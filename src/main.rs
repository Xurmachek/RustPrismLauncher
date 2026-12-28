mod account;
mod instance;
mod launch;
mod settings;
mod theme;
mod ui;

use egui::IconData;
use std::sync::Arc;
use ui::PrismApp;

fn load_window_icon() -> Option<Arc<IconData>> {
    let bytes = include_bytes!("../assets/rust_prism_icon.png");
    let img = image::load_from_memory(bytes).ok()?.to_rgba8();
    let (width, height) = img.dimensions();
    Some(Arc::new(IconData {
        rgba: img.into_raw(),
        width,
        height,
    }))
}

fn main() -> eframe::Result<()> {
    env_logger::init();

    let mut viewport = egui::ViewportBuilder::default()
        .with_title("RustPrismLauncher")
        .with_inner_size([1024.0, 640.0])
        .with_min_inner_size([760.0, 480.0]);

    if let Some(icon) = load_window_icon() {
        viewport = viewport.with_icon(icon);
    }

    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };

    eframe::run_native(
        "RustPrismLauncher",
        options,
        Box::new(|cc| Ok(Box::new(PrismApp::new(cc)))),
    )
}
