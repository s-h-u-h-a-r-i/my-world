use eframe::egui;

use super::PlaybackAction;
use crate::ui::{components::icon_button, icons};

pub fn show(ui: &mut egui::Ui) -> Option<PlaybackAction> {
    let step = icon_button::show(ui, icons::step_forward(), "Advance tick");

    if step.clicked() {
        return Some(PlaybackAction::Step);
    }

    None
}
