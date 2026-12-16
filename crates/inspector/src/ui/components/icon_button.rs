use eframe::egui;

const ICON_SIZE: f32 = 16.0;
const BUTTON_SIZE: f32 = 28.0;
const PADDING: f32 = (BUTTON_SIZE - ICON_SIZE) / 2.0;

pub fn show(ui: &mut egui::Ui, source: egui::ImageSource<'_>, label: &str) -> egui::Response {
    ui.scope(|ui| {
        ui.spacing_mut().button_padding = egui::Vec2::splat(PADDING);

        let icon = egui::Image::new(source)
            .fit_to_exact_size(egui::Vec2::splat(ICON_SIZE))
            .alt_text(label);

        let button = egui::Button::new(icon)
            .image_tint_follows_text_color(true)
            .min_size(egui::Vec2::splat(BUTTON_SIZE));

        ui.add(button).accessible_name(label).on_hover_text(label)
    })
    .inner
}
