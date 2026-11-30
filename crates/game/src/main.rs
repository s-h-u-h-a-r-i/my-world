mod presentation;

use std::time::Duration;

use bevy::prelude::*;
use bevy::settings::{
    ReflectSettingsGroup, SaveSettingsDeferred, SaveSettingsSync, SettingsGroup, SettingsPlugin,
};
use bevy::window::{ExitCondition, Monitor, PrimaryWindow, WindowCloseRequested, WindowPosition};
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
        .add_systems(Startup, restore_window_position)
        .add_systems(Update, (update_window_settings, on_window_close))
        .run();
}

#[derive(Resource, SettingsGroup, Reflect, Default)]
#[reflect(Resource, SettingsGroup, Default)]
#[settings_group(group = "window")]
struct WindowSettings {
    position: Option<IVec2>,
}

fn restore_window_position(
    mut window: Single<&mut Window, With<PrimaryWindow>>,
    monitors: Query<&Monitor>,
    mut settings: ResMut<WindowSettings>,
    mut commands: Commands,
) {
    let Some(position) = settings.position else {
        return;
    };
    if monitors
        .iter()
        .any(|monitor| window_position_is_reachable(position, &window, monitor))
    {
        window.position = WindowPosition::new(position);
    } else if !monitors.is_empty() {
        settings.position = None;
        commands.queue(SaveSettingsDeferred(Duration::from_millis(500)));
    }
}

fn update_window_settings(
    mut move_events: MessageReader<WindowMoved>,
    window: Single<(Entity, &Window), With<PrimaryWindow>>,
    monitors: Query<&Monitor>,
    mut settings: ResMut<WindowSettings>,
    mut commands: Commands,
) {
    let (entity, window) = *window;
    let Some(event) = move_events
        .read()
        .filter(|event| event.window == entity)
        .last()
    else {
        return;
    };
    let position = event.position;
    if settings.position != Some(position)
        && monitors
            .iter()
            .any(|monitor| window_position_is_reachable(position, window, monitor))
    {
        settings.position = Some(position);
        commands.queue(SaveSettingsDeferred(Duration::from_millis(500)));
    }
}

fn window_position_is_reachable(position: IVec2, window: &Window, monitor: &Monitor) -> bool {
    let monitor_origin = monitor.physical_position.as_i64vec2();
    let monitor_end = monitor_origin + monitor.physical_size().as_i64vec2();
    let window_origin = position.as_i64vec2();
    let scale = monitor.scale_factor;
    let window_right = window_origin.x + (f64::from(window.width()) * scale) as i64;
    let visible_width = window_right.min(monitor_end.x) - window_origin.x.max(monitor_origin.x);

    // Require a usable strip near the top so the player can grab the window.
    let title_bar_y = window_origin.y + (16.0 * scale) as i64;
    let min_visible_width = (64.0 * scale) as i64;
    visible_width >= min_visible_width && (monitor_origin.y..monitor_end.y).contains(&title_bar_y)
}

fn on_window_close(mut close_events: MessageReader<WindowCloseRequested>, mut commands: Commands) {
    if close_events.read().next().is_some() {
        commands.queue(SaveSettingsSync::IfChanged);
        commands.write_message(AppExit::Success);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn restores_window_only_when_its_title_bar_is_reachable() {
        let secondary_position = IVec2::new(-1600, 100);
        for (monitor_origins, expected) in [
            (vec![IVec2::ZERO], WindowPosition::Automatic),
            (
                vec![IVec2::ZERO, IVec2::new(-1920, 0)],
                WindowPosition::At(secondary_position),
            ),
        ] {
            let mut app = App::new();
            app.insert_resource(WindowSettings {
                position: Some(secondary_position),
            })
            .add_systems(Startup, restore_window_position);
            let window = app
                .world_mut()
                .spawn((Window::default(), PrimaryWindow))
                .id();
            for physical_position in monitor_origins {
                app.world_mut().spawn(Monitor {
                    name: None,
                    physical_width: 1920,
                    physical_height: 1080,
                    physical_position,
                    refresh_rate_millihertz: None,
                    scale_factor: 1.0,
                    video_modes: Vec::new(),
                });
            }

            app.update();

            assert_eq!(
                app.world().get::<Window>(window).unwrap().position,
                expected
            );
        }
    }
}
