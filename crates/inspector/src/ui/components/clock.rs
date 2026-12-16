use eframe::egui;
use simulation::GameClock;

pub fn show(ui: &mut egui::Ui, clock: &GameClock) {
    ui.horizontal(|ui| {
        ui.strong(format!("Day {}", clock.day()));

        ui.separator();

        ui.monospace(format!("{:02}:{:02}", clock.hour(), clock.minute()));
    });
}
