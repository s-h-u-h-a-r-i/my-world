use eframe::egui;

const HEIGHT: f32 = 40.0;

pub fn show<L, R>(
    ui: &mut egui::Ui,
    left: impl FnOnce(&mut egui::Ui) -> L,
    right: impl FnOnce(&mut egui::Ui) -> R,
) -> (L, R) {
    egui::Panel::top("toolbar")
        .exact_size(HEIGHT)
        .show(ui, |ui| {
            ui.horizontal_centered(|ui| {
                let left = left(ui);
                let layout = egui::Layout::right_to_left(egui::Align::Center);
                let right = ui.with_layout(layout, right).inner;
                (left, right)
            })
            .inner
        })
        .inner
}
