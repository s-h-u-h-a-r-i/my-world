use eframe::egui::{Context, FontData, FontDefinitions, FontFamily};

macro_rules! include_font {
    ($path:literal) => {
        include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), "/assets/fonts/", $path))
    };
}

const INTER: &[u8] = include_font!("inter/Inter-Regular.ttf");
const JETBRAINS_MONO: &[u8] = include_font!("jetbrains-mono/JetBrainsMono-Regular.ttf");

pub(super) fn apply(ctx: &Context) {
    let mut fonts = FontDefinitions::default();

    register(&mut fonts, "Inter", INTER, FontFamily::Proportional);
    register(
        &mut fonts,
        "JetBrains Mono",
        JETBRAINS_MONO,
        FontFamily::Monospace,
    );

    ctx.set_fonts(fonts);
}

fn register(fonts: &mut FontDefinitions, name: &str, data: &'static [u8], family: FontFamily) {
    fonts
        .font_data
        .insert(name.to_owned(), FontData::from_static(data).into());

    fonts
        .families
        .entry(family)
        .or_default()
        .insert(0, name.to_owned());
}
