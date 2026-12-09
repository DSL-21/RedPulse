#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::sync::Arc;

mod app;
mod engine;
mod recon;
mod report;

fn main() -> eframe::Result<()> {
    let icon = eframe::icon_data::from_png_bytes(include_bytes!("../assets/redpulse-icon.png"))
        .expect("embedded RedPulse icon must be a valid PNG");

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("RedPulse")
            .with_inner_size([1040.0, 700.0])
            .with_min_inner_size([840.0, 580.0])
            .with_icon(Arc::new(icon)),
        ..Default::default()
    };

    eframe::run_native(
        "RedPulse",
        options,
        Box::new(|cc| Ok(Box::new(app::RedPulseApp::new(cc)))),
    )
}
