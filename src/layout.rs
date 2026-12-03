use eframe::egui;

pub fn main_layout(ui: &mut egui::Ui, content: impl FnOnce(&mut egui::Ui)) {
    egui::Frame::default()
        .fill(egui::Color32::from_rgb(50, 50, 50))
        .inner_margin(egui::Margin::same(15))
        .show(ui, |ui| {
            content(ui);
        });
}
