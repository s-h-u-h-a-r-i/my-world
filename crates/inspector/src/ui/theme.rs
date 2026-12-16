use eframe::egui;

pub mod colours;
pub mod spacing;

pub fn apply(ctx: &egui::Context) {
    ctx.set_theme(egui::Theme::Dark);

    ctx.global_style_mut(|style| {
        configure_spacing(style);
        configure_visuals(&mut style.visuals);
    });
}

fn configure_spacing(style: &mut egui::Style) {
    style.spacing.item_spacing = egui::vec2(spacing::SM, spacing::SM);
    style.spacing.button_padding = egui::vec2(spacing::MD, spacing::XS);
    style.spacing.interact_size.y = 28.0;
}

fn configure_visuals(visuals: &mut egui::Visuals) {
    visuals.panel_fill = colours::BACKGROUND;
    visuals.window_fill = colours::SURFACE;

    visuals.weak_text_color = Some(colours::MUTED);
    visuals.hyperlink_color = colours::ACCENT;

    visuals.warn_fg_color = colours::WARNING;
    visuals.error_fg_color = colours::DANGER;

    visuals.selection.bg_fill = colours::ACCENT.gamma_multiply(0.2);
    visuals.selection.stroke = egui::Stroke::new(1.0, colours::ACCENT);

    let widgets = &mut visuals.widgets;

    widgets.noninteractive.fg_stroke.color = colours::TEXT;
    widgets.noninteractive.bg_stroke = egui::Stroke::new(1.0, colours::BORDER);

    widgets.inactive.weak_bg_fill = colours::ELEVATED;
    widgets.inactive.fg_stroke.color = colours::TEXT;

    widgets.hovered.weak_bg_fill = colours::HOVER;
    widgets.hovered.fg_stroke.color = colours::ACCENT;

    widgets.active.weak_bg_fill = colours::SURFACE;
    widgets.active.fg_stroke.color = colours::ACCENT;
}
