use eframe::egui;

use crate::MainApp;
use crate::layout::main_layout;

impl MainApp {
    pub fn render_body(&mut self, ui: &mut egui::Ui) {
        let mut text_edit_focused = false;

        let text_color = if self.is_focused {
            egui::Color32::from_rgb(250, 250, 250)
        } else {
            egui::Color32::from_rgb(150, 150, 150)
        };

        main_layout(ui, |ui| {
            ui.heading(egui::RichText::new("Przykładowy tekst:").color(text_color));

            // Input TextEdit
            let response = ui.add(
                egui::TextEdit::multiline(&mut self.text)
                    .desired_width(f32::INFINITY)
                    .char_limit(125)
                    .desired_rows(4)
                    .background_color(egui::Color32::from_rgb(35, 35, 35))
                    .text_color(text_color),
            );

            text_edit_focused = response.has_focus();

            ui.add_space(15.0);

            ui.heading(egui::RichText::new("Wpisywany tekst:").color(text_color));

            // Output TextEdit
            let output = egui::TextEdit::multiline(&mut self.output)
                .desired_width(f32::INFINITY)
                .desired_rows(4)
                .interactive(false)
                .background_color(egui::Color32::from_rgb(35, 35, 35))
                .text_color(text_color);

            let response = ui.add(output);

            // Scroll to the last character
            if !self.output.is_empty() {
                response.scroll_to_me(Some(egui::Align::BOTTOM));
            }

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

        // // Enter text editing mode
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
    }
}
