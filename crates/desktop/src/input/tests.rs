use application::PlayedCharacter;
use bevy::input::mouse::AccumulatedMouseMotion;
use bevy::prelude::*;
use bevy::window::{CursorGrabMode, CursorOptions, PrimaryWindow};
use simulation::{DVec3, WorldPosition};

use super::PlayerInputPlugin;
use crate::presentation::PresentationPlugin;

fn input_app() -> (App, Entity) {
    let mut app = App::new();

    app.init_resource::<ButtonInput<KeyCode>>()
        .init_resource::<ButtonInput<MouseButton>>()
        .init_resource::<AccumulatedMouseMotion>()
        .init_resource::<Assets<Mesh>>()
        .init_resource::<Assets<StandardMaterial>>()
        .add_plugins((PlayerInputPlugin, PresentationPlugin));

    let mut window = Window::default();
    window.focused = true;
    window.set_cursor_position(Some(Vec2::new(100.0, 100.0)));

    let window = app
        .world_mut()
        .spawn((window, CursorOptions::default(), PrimaryWindow))
        .id();

    let character = app.world_mut().spawn(WorldPosition::new(DVec3::ZERO)).id();

    app.insert_resource(PlayedCharacter(character));
    app.update();

    (app, window)
}

fn frame(app: &mut App, motion: Vec2, click: bool, escape: bool) {
    {
        let mut mouse = app.world_mut().resource_mut::<ButtonInput<MouseButton>>();

        mouse.reset_all();

        if click {
            mouse.press(MouseButton::Left);
        }
    }

    {
        let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();

        keys.reset_all();

        if escape {
            keys.press(KeyCode::Escape);
        }
    }

    app.world_mut()
        .resource_mut::<AccumulatedMouseMotion>()
        .delta = motion;

    app.update();
}

fn view(app: &mut App) -> Transform {
    let world = app.world_mut();

    *world
        .query_filtered::<&Transform, With<Camera3d>>()
        .single(world)
        .unwrap()
}

fn assert_capture(app: &App, window: Entity, active: bool) {
    let cursor = app.world().get::<CursorOptions>(window).unwrap();

    assert_eq!(cursor.visible, !active);
    assert_eq!(
        cursor.grab_mode,
        if active {
            CursorGrabMode::Locked
        } else {
            CursorGrabMode::None
        }
    );
}

#[test]
fn capture_discards_initial_motion_then_mouse_look_works() {
    let (mut app, window) = input_app();
    let before = view(&mut app);

    frame(&mut app, Vec2::splat(1000.0), true, false);

    assert_capture(&app, window, true);
    assert_eq!(view(&mut app), before);

    frame(&mut app, Vec2::new(20.0, -10.0), false, false);

    let after = view(&mut app);

    assert!(after.forward().x > before.forward().x);
    assert!(after.forward().y > before.forward().y);
}

#[test]
fn escape_releases_the_cursor_and_stops_look_input() {
    let (mut app, window) = input_app();

    frame(&mut app, Vec2::ZERO, true, false);
    frame(&mut app, Vec2::new(20.0, 0.0), false, false);

    let before = view(&mut app);

    frame(&mut app, Vec2::splat(500.0), false, true);

    assert_capture(&app, window, false);
    assert_eq!(view(&mut app), before);

    frame(&mut app, Vec2::splat(500.0), false, false);

    assert_eq!(view(&mut app), before);
}

#[test]
fn focus_loss_releases_capture_and_requires_a_new_click() {
    let (mut app, window) = input_app();

    frame(&mut app, Vec2::ZERO, true, false);

    let before = view(&mut app);

    app.world_mut().get_mut::<Window>(window).unwrap().focused = false;

    frame(&mut app, Vec2::splat(500.0), false, false);

    assert_capture(&app, window, false);
    assert_eq!(view(&mut app), before);

    app.world_mut().get_mut::<Window>(window).unwrap().focused = true;

    frame(&mut app, Vec2::splat(500.0), false, false);

    assert_capture(&app, window, false);
    assert_eq!(view(&mut app), before);

    frame(&mut app, Vec2::splat(500.0), true, false);

    assert_capture(&app, window, true);
    assert_eq!(view(&mut app), before);

    frame(&mut app, Vec2::new(20.0, 0.0), false, false);

    assert_ne!(view(&mut app), before);
}

#[test]
fn clicking_outside_the_window_does_not_capture_the_cursor() {
    let (mut app, window) = input_app();
    let before = view(&mut app);

    app.world_mut()
        .get_mut::<Window>(window)
        .unwrap()
        .set_cursor_position(None);

    frame(&mut app, Vec2::splat(500.0), true, false);

    assert_capture(&app, window, false);
    assert_eq!(view(&mut app), before);
}
