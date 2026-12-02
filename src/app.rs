use eframe::egui;

use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
    mpsc,
};

use crate::key_writer::write_on;
use crate::layout::main_layout;

#[derive(Default)]
pub struct MainApp {
    pub text: String,
    pub output: String,

    is_focused: bool,
    pub running: Option<Arc<AtomicBool>>,

    left_hand: bool,
    image_receiver: Option<mpsc::Receiver<char>>,
}

impl eframe::App for MainApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let focused = ui.ctx().input(|i| i.viewport().focused.unwrap_or(false));

        self.text = "Lorem ipsum dolor sit amet, consectetur adipiscing elit. Sed do eiusmod tempor incididunt ut labore et dolore magna aliqua. Ut enim ad minim veniam, quis nostrud exercitation ullamco laboris nisi ut aliquip ex ea commodo consequat.".to_string();

        // Window gained focus
        if focused && !self.is_focused {
            self.output.clear();

            let running = Arc::new(AtomicBool::new(true));
            let (tx, rx) = mpsc::channel();

            write_on(self.text.clone(), running.clone(), tx);

            self.running = Some(running);
            self.image_receiver = Some(rx);
        }

        // Window lost focus
        if !focused && self.is_focused {
            if let Some(running) = &self.running {
                running.store(false, Ordering::Relaxed);
            }

            self.running = None;
            self.image_receiver = None;
        }

        self.is_focused = focused;

        // Receive characters
        if let Some(rx) = &self.image_receiver {
            while let Ok(c) = rx.try_recv() {
                self.output.push(c);

                // Alternate hands
                self.left_hand = !self.left_hand;
            }
        }

        // Main layout
        main_layout(ui, |ui| {
            ui.heading("Przykładowy tekst:");

            ui.add(egui::TextEdit::multiline(&mut self.text).desired_width(f32::INFINITY));

            ui.separator();

            ui.heading("Wpisywany tekst:");

            let output = egui::TextEdit::multiline(&mut self.output)
                .desired_width(f32::INFINITY)
                .desired_rows(5)
                .interactive(false);

            let response = ui.add(output);

            // Scroll to the last character
            if !self.output.is_empty() {
                response.scroll_to_me(Some(egui::Align::BOTTOM));
            }

            ui.separator();

            ui.label(format!("Window focused: {}", self.is_focused));

            // Display image
            let image = if !self.is_focused {
                egui::include_image!("../assets/left_grayscale.png")
            } else if self.left_hand {
                egui::include_image!("../assets/left.png")
            } else {
                egui::include_image!("../assets/right.png")
            };

            ui.centered_and_justified(|ui| {
                ui.image(image);
            });
        });

        // Keep UI updated
        if self.running.is_some() {
            ui.ctx()
                .request_repaint_after(std::time::Duration::from_millis(30));
        }
    }
}
