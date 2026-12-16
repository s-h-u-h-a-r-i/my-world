use eframe::egui;

use super::icon_button;
use crate::ui::icons;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlaybackAction {
    Step,
}

pub fn show(ui: &mut egui::Ui) -> Option<PlaybackAction> {
    let step = icon_button::show(ui, icons::step_forward(), "Advance tick");

    if step.clicked() {
        return Some(PlaybackAction::Step);
    }

    None
}
