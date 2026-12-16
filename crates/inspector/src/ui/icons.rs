use eframe::egui;

macro_rules! include_icon {
    ($path:literal) => {
        egui::include_image!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/lucide/",
            $path
        ))
    };
}

pub fn step_forward() -> egui::ImageSource<'static> {
    include_icon!("step-forward.svg")
}
