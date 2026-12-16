use eframe::egui;
use simulation::GameClock;

use crate::ui::components::{
    clock,
    playback_controls::{self, PlaybackAction},
};

const HEIGHT: f32 = 40.0;

pub fn show(ui: &mut egui::Ui, game_clock: &GameClock) -> Option<PlaybackAction> {
    let mut action = None;

    egui::Panel::top("toolbar")
        .exact_size(HEIGHT)
        .show(ui, |ui| {
            ui.horizontal_centered(|ui| {
                clock::show(ui, game_clock);

                let layout = egui::Layout::right_to_left(egui::Align::Center);

                ui.with_layout(layout, |ui| {
                    action = playback_controls::show(ui);
                })
            })
        });

    action
}
