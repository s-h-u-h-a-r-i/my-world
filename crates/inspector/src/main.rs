use eframe::egui;

mod app;
mod features;
mod ui;

use app::InspectorApp;

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1000.0, 650.0])
            .with_min_inner_size([480.0, 320.0]),
        ..Default::default()
    };

    eframe::run_native(
        "My World | Inspector",
        options,
        Box::new(|cc| {
            egui_extras::install_image_loaders(&cc.egui_ctx);

            ui::theme::apply(&cc.egui_ctx);

            Ok(Box::new(InspectorApp::default()))
        }),
    )
}
