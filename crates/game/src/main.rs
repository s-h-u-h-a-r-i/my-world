mod presentation;

use std::time::Duration;

use bevy::prelude::*;
use bevy::settings::{
    ReflectSettingsGroup, SaveSettingsDeferred, SaveSettingsSync, SettingsGroup, SettingsPlugin,
};
use bevy::window::{ExitCondition, WindowCloseRequested, WindowPosition};
use simulation::SimulationPlugin;

use presentation::PresentationPlugin;

fn main() {
    App::new()
        .add_plugins((
            DefaultPlugins.set(WindowPlugin {
                exit_condition: ExitCondition::DontExit,
                primary_window: Some(Window {
                    title: "My World".into(),
                    ..default()
                }),
                ..default()
            }),
            SimulationPlugin,
            PresentationPlugin,
        ))
        .add_plugins(SettingsPlugin::new("my_world"))
        .add_plugins(init_window_settings)
        .add_systems(Update, (update_window_settings, on_window_close))
        .run();
}

#[derive(Resource, SettingsGroup, Reflect, Default, Clone, PartialEq)]
#[reflect(Resource, SettingsGroup, Default)]
#[settings_group(group = "window")]
struct WindowSettings {
    position: Option<IVec2>,
}

fn init_window_settings(app: &mut App) {
    let world = app.world_mut();
    let Some(settings) = world.get_resource::<WindowSettings>().cloned() else {
        return;
    };

    let Ok(mut window) = world.query::<&mut Window>().single_mut(world) else {
        warn!("primary window not found while restoring settings");
        return;
    };

    if let Some(position) = settings.position {
        window.position = WindowPosition::new(position);
    }
}

fn update_window_settings(
    mut move_events: MessageReader<WindowMoved>,
    windows: Query<&Window>,
    mut settings: ResMut<WindowSettings>,
    mut commands: Commands,
) {
    if move_events.read().next().is_none() {
        return;
    }

    let Ok(window) = windows.single() else {
        return;
    };

    let position = match window.position {
        WindowPosition::At(position) => Some(position),
        _ => None,
    };

    if settings.set_if_neq(WindowSettings { position }) {
        commands.queue(SaveSettingsDeferred(Duration::from_millis(500)));
    }
}

fn on_window_close(
    mut close_events: MessageReader<WindowCloseRequested>,
    mut commands: Commands,
) {
    if close_events.read().next().is_some() {
        commands.queue(SaveSettingsSync::IfChanged);
        commands.write_message(AppExit::Success);
    }
}
