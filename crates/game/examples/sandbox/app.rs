use bevy::prelude::*;
use my_world::rendering::palette;

use crate::playback::REPLAY_SHORTCUT;

pub(super) fn run_scenario(name: &str, install: fn(&mut App) -> Result<()>) -> Result<AppExit> {
    let (_, key_label) = REPLAY_SHORTCUT;
    let mut app = App::new();
    install(&mut app).with_context(|| format!("could not initialize {name}"))?;
    app.insert_resource(ClearColor(palette::NIGHT_BLUE))
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: format!("Sandbox | {name} | {key_label} to replay"),
                ..default()
            }),
            ..default()
        }));
    Ok(app.run())
}
