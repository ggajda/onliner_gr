#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod body;
mod key_writer;
mod layout;

use crate::app::MainApp;
use eframe::egui;

fn main() -> eframe::Result {
    let icon = include_bytes!("../assets/icon.ico");

    let image = image::load_from_memory(icon)
        .expect("Nie można załadować ikony")
        .to_rgba8();

    let (width, height) = image.dimensions();

    let icon_data = egui::IconData {
        rgba: image.into_raw(),
        width,
        height,
    };

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_icon(icon_data)
            .with_inner_size([250.0, 500.0])
            .with_position(egui::Pos2::new(0.0, 0.0))
            .with_minimize_button(false)
            .with_maximize_button(false),
        ..Default::default()
    };

    let title = format!("Onliner-GR v{}", env!("CARGO_PKG_VERSION"));

    eframe::run_native(
        title.as_str(),
        options,
        Box::new(|cc| {
            // let mut visuals = egui::Visuals::dark();

            // visuals.window_fill = egui::Color32::from_rgb(25, 25, 25);
            // visuals.panel_fill = egui::Color32::from_rgb(25, 25, 25);
            // visuals.extreme_bg_color = egui::Color32::from_rgb(35, 35, 35);

            // cc.egui_ctx.set_visuals(visuals);

            egui_extras::install_image_loaders(&cc.egui_ctx);
            Ok(Box::<MainApp>::default())
        }),
    )
}
