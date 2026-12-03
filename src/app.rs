use eframe::egui;

use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
    mpsc,
};

use crate::key_writer::{WriterMessage, write_on};
use crate::layout::main_layout;

pub struct MainApp {
    pub text: String,
    pub output: String,

    is_focused: bool,
    is_editing: bool,

    pub running: Option<Arc<AtomicBool>>,

    left_hand: bool,
    image_receiver: Option<mpsc::Receiver<WriterMessage>>,
}

impl Default for MainApp {
    fn default() -> Self {
        Self {
            text: "Lorem ipsum dolor sit amet, consectetur adipiscing elit, sed do eiusmod tempor incididunt ut labore et dolore magna aliqua.".to_string(),
            output: String::new(),
            is_focused: false,
            is_editing: false,
            running: None,
            left_hand: false,
            image_receiver: None,
        }
    }
}

impl MainApp {
    // Start automatic typing
    fn start_typing(&mut self) {
        if self.text.is_empty() || self.running.is_some() {
            return;
        }

        self.output.clear();
        self.left_hand = false;

        let running = Arc::new(AtomicBool::new(true));
        let (tx, rx) = mpsc::channel();

        write_on(self.text.clone(), running.clone(), tx);

        self.running = Some(running);
        self.image_receiver = Some(rx);
    }

    // Stop automatic typing
    fn stop_typing(&mut self) {
        if let Some(running) = &self.running {
            running.store(false, Ordering::Relaxed);
        }

        self.running = None;
        self.image_receiver = None;
    }
}

impl eframe::App for MainApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let focused = ui.ctx().input(|i| i.viewport().focused.unwrap_or(false));

        // Window gained focus
        if focused && !self.is_focused && !self.is_editing {
            self.start_typing();
        }

        // Window lost focus
        if !focused && self.is_focused {
            self.stop_typing();
        }

        self.is_focused = focused;

        // Receive messages from writer thread
        if let Some(rx) = &self.image_receiver {
            while let Ok(message) = rx.try_recv() {
                match message {
                    WriterMessage::Character(c) => {
                        self.output.push(c);

                        // Alternate hands
                        self.left_hand = !self.left_hand;
                    }

                    WriterMessage::ClearOutput => {
                        self.output.clear();
                    }
                }
            }
        }

        // Main layout
        let mut text_edit_focused = false;

        main_layout(ui, |ui| {
            ui.heading(
                egui::RichText::new("Przykładowy tekst:")
                    .color(egui::Color32::from_rgb(180, 180, 180)),
            );

            // Input TextEdit
            let response = ui.add(
                egui::TextEdit::multiline(&mut self.text)
                    .desired_width(f32::INFINITY)
                    .desired_rows(3)
                    .background_color(egui::Color32::from_rgb(35, 35, 35)),
            );

            text_edit_focused = response.has_focus();

            ui.separator();

            ui.heading(
                egui::RichText::new("Wpisywany tekst:")
                    .color(egui::Color32::from_rgb(180, 180, 180)),
            );

            // Output TextEdit
            let output = egui::TextEdit::multiline(&mut self.output)
                .desired_width(f32::INFINITY)
                .desired_rows(3)
                .interactive(false)
                .background_color(egui::Color32::from_rgb(35, 35, 35));

            let response = ui.add(output);

            // Scroll to the last character
            if !self.output.is_empty() {
                response.scroll_to_me(Some(egui::Align::BOTTOM));
            }

            ui.separator();

            // Display image
            let image = if !self.is_focused || self.is_editing {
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

        // Enter text editing mode
        if text_edit_focused && !self.is_editing {
            self.is_editing = true;
            self.stop_typing();
        }

        // Leave text editing mode
        if !text_edit_focused && self.is_editing {
            self.is_editing = false;

            if self.is_focused {
                self.start_typing();
            }
        }

        // Keep UI updated
        if self.running.is_some() {
            ui.ctx()
                .request_repaint_after(std::time::Duration::from_millis(30));
        }
    }
}
