use eframe::egui;

use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
    mpsc::Receiver,
};

use crate::key_writer::write_on_screen;

#[derive(Default)]
pub struct MainApp {
    pub text: String,
    is_focused: bool,
    pub running: Option<Arc<AtomicBool>>,

    left_hand: bool,
    image_receiver: Option<Receiver<bool>>,
}

impl eframe::App for MainApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let focused = ui.ctx().input(|i| i.viewport().focused.unwrap_or(false));

        // Window gained focus
        if focused && !self.is_focused {
            let running = Arc::new(AtomicBool::new(true));

            let (tx, rx) = std::sync::mpsc::channel();

            write_on_screen(self.text.clone(), running.clone(), tx);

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

        // Receive hand changes
        if let Some(rx) = &self.image_receiver {
            if let Some(left) = rx.try_iter().last() {
                self.left_hand = left;
            }
        }

        ui.heading("Keyboard simulation");

        ui.add(egui::TextEdit::singleline(&mut self.text).desired_width(300.0));

        ui.label(format!("Window focused: {}", self.is_focused));

        // Display image
        let image = if self.left_hand {
            egui::include_image!("../assets/left.png")
        } else {
            egui::include_image!("../assets/right.png")
        };

        ui.image(image);

        // Keep UI updated
        if self.running.is_some() {
            ui.ctx()
                .request_repaint_after(std::time::Duration::from_millis(30));
        }
    }
}
