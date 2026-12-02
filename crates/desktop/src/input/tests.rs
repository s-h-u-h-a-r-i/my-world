use application::{ApplicationPlugin, PlayedCharacter};
use bevy::input::mouse::AccumulatedMouseMotion;
use bevy::prelude::*;
use bevy::time::{TimePlugin, TimeUpdateStrategy};
use bevy::window::{CursorGrabMode, CursorOptions, PrimaryWindow};
use simulation::{
    Character, DVec3, MovementIntent, MovementSpeed, SimulationPlugin, WorldPosition,
};

use super::PlayerInputPlugin;
use crate::presentation::PresentationPlugin;

fn input_app() -> (App, Entity) {
    let mut app = App::new();

    app.init_resource::<ButtonInput<KeyCode>>()
        .init_resource::<ButtonInput<MouseButton>>()
        .init_resource::<AccumulatedMouseMotion>()
        .init_resource::<Assets<Mesh>>()
        .init_resource::<Assets<StandardMaterial>>()
        .add_plugins((
            TimePlugin,
            SimulationPlugin,
            ApplicationPlugin,
            PlayerInputPlugin,
            PresentationPlugin,
        ))
        .insert_resource(TimeUpdateStrategy::FixedTimesteps(0));

    let mut window = Window::default();
    window.focused = true;
    window.set_cursor_position(Some(Vec2::new(100.0, 100.0)));

    let window = app
        .world_mut()
        .spawn((window, CursorOptions::default(), PrimaryWindow))
        .id();

    let character = app
        .world_mut()
        .spawn((
            Character,
            WorldPosition::new(DVec3::ZERO),
            MovementIntent::default(),
            MovementSpeed::new(2.0),
        ))
        .id();

    app.insert_resource(PlayedCharacter(character));
    app.update();

    (app, window)
}

fn frame(app: &mut App, motion: Vec2, click: bool, escape: bool) {
    frame_with_keys(app, motion, click, escape, &[]);
}

fn frame_with_keys(app: &mut App, motion: Vec2, click: bool, escape: bool, held: &[KeyCode]) {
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

        for key in held {
            keys.press(*key);
        }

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

fn movement_app() -> (App, Entity) {
    let (mut app, window) = input_app();

    // Acquire controls before advancing simulation time.
    frame(&mut app, Vec2::ZERO, true, false);
    app.insert_resource(TimeUpdateStrategy::FixedTimesteps(1));

    (app, window)
}

fn played_position(app: &App) -> DVec3 {
    let played = app.world().resource::<PlayedCharacter>().0;

    app.world()
        .get::<WorldPosition>(played)
        .unwrap()
        .coordinates()
}

#[test]
fn wasd_directions_are_relative_to_camera_yaw() {
    use crate::presentation::CameraLookRequested;

    let cases = [
        (0.0_f32, KeyCode::KeyW, DVec3::NEG_Z),
        (0.0, KeyCode::KeyS, DVec3::Z),
        (0.0, KeyCode::KeyA, DVec3::NEG_X),
        (0.0, KeyCode::KeyD, DVec3::X),
        (90.0, KeyCode::KeyW, DVec3::NEG_X),
        (90.0, KeyCode::KeyS, DVec3::X),
        (90.0, KeyCode::KeyA, DVec3::Z),
        (90.0, KeyCode::KeyD, DVec3::NEG_Z),
    ];

    for (yaw, key, expected) in cases {
        let (mut app, _) = movement_app();

        app.world_mut()
            .write_message(CameraLookRequested::new(yaw.to_radians(), 0.0));

        frame_with_keys(&mut app, Vec2::ZERO, false, false, &[key]);

        let played = app.world().resource::<PlayedCharacter>().0;
        let intent = app
            .world()
            .get::<MovementIntent>(played)
            .unwrap()
            .direction();

        assert!(intent.distance(expected) < 1e-6);
        assert!(played_position(&app).distance(expected * (2.0 / 60.0)) < 1e-6);
    }
}

#[test]
fn diagonal_input_keeps_walking_speed_and_the_camera_follows() {
    let (mut app, _) = movement_app();
    let before = view(&mut app);

    for _ in 0..60 {
        frame_with_keys(
            &mut app,
            Vec2::ZERO,
            false,
            false,
            &[KeyCode::KeyW, KeyCode::KeyD],
        );
    }

    let expected = DVec3::new(1.0, 0.0, -1.0).normalize() * 2.0;
    let position = played_position(&app);

    assert!(position.distance(expected) < 1e-6);

    let after = view(&mut app);

    assert!((after.translation - before.translation).distance(position.as_vec3()) < 1e-5);
    assert!(after.forward().distance(*before.forward()) < 1e-6);
}

#[test]
fn simultaneous_mouse_look_and_walking_use_current_yaw_and_ignore_pitch() {
    let (mut app, _) = movement_app();

    // 600 pixels turns 90 degrees with the current 0.15 degrees/pixel sensitivity.
    frame_with_keys(
        &mut app,
        Vec2::new(-600.0, -10000.0),
        false,
        false,
        &[KeyCode::KeyW],
    );

    assert!(played_position(&app).distance(DVec3::NEG_X * (2.0 / 60.0)) < 1e-6);
    assert!(view(&mut app).forward().y.abs() > 0.1);

    // Change pitch to the other limit while continuing to walk.
    frame_with_keys(
        &mut app,
        Vec2::new(0.0, 20000.0),
        false,
        false,
        &[KeyCode::KeyW],
    );

    assert!(played_position(&app).distance(DVec3::NEG_X * (4.0 / 60.0)) < 1e-6);
    assert_eq!(played_position(&app).y, 0.0);
}

#[test]
fn releasing_keys_and_opposing_keys_stop_movement_without_affecting_another_character() {
    let (mut app, _) = movement_app();
    let other = app
        .world_mut()
        .spawn((
            Character,
            WorldPosition::new(DVec3::X * 5.0),
            MovementIntent::default(),
            MovementSpeed::new(2.0),
        ))
        .id();

    frame_with_keys(&mut app, Vec2::ZERO, false, false, &[KeyCode::KeyW]);
    let stopped_at = played_position(&app);

    frame(&mut app, Vec2::ZERO, false, false);
    assert_eq!(played_position(&app), stopped_at);

    frame_with_keys(
        &mut app,
        Vec2::ZERO,
        false,
        false,
        &[KeyCode::KeyW, KeyCode::KeyS, KeyCode::KeyA, KeyCode::KeyD],
    );

    assert_eq!(played_position(&app), stopped_at);
    assert_eq!(
        app.world()
            .get::<WorldPosition>(other)
            .unwrap()
            .coordinates(),
        DVec3::X * 5.0
    );
}

#[test]
fn releasing_capture_stops_held_movement_and_requires_a_new_click() {
    for lose_focus in [false, true] {
        let (mut app, window) = movement_app();

        frame_with_keys(&mut app, Vec2::ZERO, false, false, &[KeyCode::KeyW]);
        let stopped_at = played_position(&app);

        if lose_focus {
            app.world_mut().get_mut::<Window>(window).unwrap().focused = false;
        }

        frame_with_keys(&mut app, Vec2::ZERO, false, !lose_focus, &[KeyCode::KeyW]);

        assert_capture(&app, window, false);
        assert_eq!(played_position(&app), stopped_at);

        app.world_mut().get_mut::<Window>(window).unwrap().focused = true;

        frame_with_keys(&mut app, Vec2::ZERO, false, false, &[KeyCode::KeyW]);
        assert_eq!(played_position(&app), stopped_at);

        frame_with_keys(&mut app, Vec2::ZERO, true, false, &[KeyCode::KeyW]);

        assert_capture(&app, window, true);
        assert!(played_position(&app).distance(stopped_at) > 0.0);
    }
}
