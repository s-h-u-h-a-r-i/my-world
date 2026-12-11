use bevy::prelude::*;
use my_world::rendering::palette;

pub(super) const REPLAY_SHORTCUT: (KeyCode, &str) = (KeyCode::KeyR, "R");

pub(super) fn run_scenario(name: &str, scenario: impl Plugin) {
    let (_, key_label) = REPLAY_SHORTCUT;
    App::new()
        .insert_resource(ClearColor(palette::NIGHT_BLUE))
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: format!("Sandbox | {name} | {key_label} to replay"),
                ..default()
            }),
            ..default()
        }))
        .add_plugins(scenario)
        .run();
}

pub(super) fn replay_requested(keyboard: Res<ButtonInput<KeyCode>>) -> bool {
    let (key, _) = REPLAY_SHORTCUT;
    keyboard.just_pressed(key)
}
