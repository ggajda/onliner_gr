use eframe::egui;

pub fn main_layout(ui: &mut egui::Ui, content: impl FnOnce(&mut egui::Ui)) {
    egui::Frame::default()
        .inner_margin(egui::Margin::same(15))
        .show(ui, |ui| {
            content(ui);
        });
}
