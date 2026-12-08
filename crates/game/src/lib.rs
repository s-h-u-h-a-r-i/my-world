pub mod rendering;

use bevy::prelude::{App, DefaultPlugins};

pub fn build_app() -> App {
    let mut app = App::new();
    app.add_plugins(DefaultPlugins);
    app
}
