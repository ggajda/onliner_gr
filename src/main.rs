#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod key_writer;
mod layout;

use crate::app::MainApp;
use eframe::egui;

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([250.0, 800.0])
            .with_position(egui::Pos2::new(0.0, 0.0))
            .with_minimize_button(false)
            .with_maximize_button(false),
        ..Default::default()
    };

    eframe::run_native(
        "Onliner-GR",
        options,
        Box::new(|cc| {
            egui_extras::install_image_loaders(&cc.egui_ctx);
            Ok(Box::<MainApp>::default())
        }),
    )
}
