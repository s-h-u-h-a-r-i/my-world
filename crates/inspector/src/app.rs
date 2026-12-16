use eframe::egui;
use simulation::Simulation;

use crate::features::{clock, playback};
use crate::ui::layout::toolbar;

#[derive(Default)]
pub struct InspectorApp {
    simulation: Simulation,
}

impl eframe::App for InspectorApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ((), action) = toolbar::show(
            ui,
            |ui| clock::show(ui, self.simulation.clock()),
            playback::controls::show,
        );

        if let Some(action) = action {
            playback::handle_action(&mut self.simulation, action);
            ui.ctx().request_repaint();
        }

        egui::CentralPanel::default().show(ui, |_ui| {});
    }
}
