use eframe::egui;
use simulation::Simulation;

use crate::ui::components::{clock, playback_controls, playback_controls::PlaybackAction};

#[derive(Default)]
pub struct InspectorApp {
    simulation: Simulation,
}

impl InspectorApp {
    fn handle_playback_action(&mut self, action: PlaybackAction) {
        match action {
            PlaybackAction::Step => self.simulation.tick(),
        }
    }
}

impl eframe::App for InspectorApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ui, |ui| {
            clock::show(ui, self.simulation.clock());

            ui.collapsing("Time controls", |ui| {
                if let Some(action) = playback_controls::show(ui) {
                    self.handle_playback_action(action);
                    ui.ctx().request_repaint();
                }
            })
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn step_advances_simulation_by_one_tick() {
        let mut app = InspectorApp::default();

        app.handle_playback_action(PlaybackAction::Step);

        assert_eq!(app.simulation.clock().elapsed_minutes(), 1);
    }
}
