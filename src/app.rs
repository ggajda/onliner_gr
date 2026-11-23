use eframe::egui;

#[derive(Default)]
pub struct MainApp;

impl eframe::App for MainApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ui, |ui| ui.heading("On-liner GR"));
    }
}
