use eframe::egui;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlaybackAction {
    Step,
}

pub fn show(ui: &mut egui::Ui) -> Option<PlaybackAction> {
    if ui.button("Advance tick").clicked() {
        return Some(PlaybackAction::Step);
    }

    None
}
