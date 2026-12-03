use application::{ApplicationPlugin, PlayedCharacter};
use bevy::input::mouse::AccumulatedMouseMotion;
use bevy::prelude::*;
use bevy::time::TimeUpdateStrategy;
use bevy::window::{CursorGrabMode, CursorOptions, PrimaryWindow};
use simulation::{
    Character, DVec3, Ground, Motion, MovementIntent, MovementSpeed, PhysicsPlugin,
    SimulationPlugin, WorldPosition,
};

use super::PlayerInputPlugin;
use crate::presentation::{CameraLookRequested, PresentationPlugin};

fn input_app() -> (App, Entity) {
    let mut app = App::new();

    app.init_resource::<ButtonInput<KeyCode>>()
        .init_resource::<ButtonInput<MouseButton>>()
        .init_resource::<AccumulatedMouseMotion>()
        .init_resource::<Assets<Mesh>>()
        .init_resource::<Assets<StandardMaterial>>()
        .add_plugins((
            MinimalPlugins,
            SimulationPlugin,
            PhysicsPlugin,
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

    app.world_mut().spawn((
        Ground::new(100.0, 100.0, 1.0),
        WorldPosition::new(DVec3::ZERO),
    ));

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
    app.finish();
    app.cleanup();
    app.update();

    (app, window)
}

fn frame(app: &mut App, keys: &[KeyCode], motion: Vec2, click: bool) {
    let mut held = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
    held.reset_all();

    for key in keys {
        held.press(*key);
    }

    let mut buttons = app.world_mut().resource_mut::<ButtonInput<MouseButton>>();
    buttons.reset_all();

    if click {
        buttons.press(MouseButton::Left);
    }

    app.world_mut()
        .resource_mut::<AccumulatedMouseMotion>()
        .delta = motion;

    app.update();
}

fn movement_app() -> (App, Entity) {
    let (mut app, window) = input_app();

    frame(&mut app, &[], Vec2::ZERO, true);
    app.insert_resource(TimeUpdateStrategy::FixedTimesteps(1));

    for _ in 0..60 {
        frame(&mut app, &[], Vec2::ZERO, false);
    }

    (app, window)
}

fn played(app: &App) -> Entity {
    app.world().resource::<PlayedCharacter>().0
}

fn position(app: &App) -> DVec3 {
    app.world()
        .get::<WorldPosition>(played(app))
        .unwrap()
        .coordinates()
}

fn intent(app: &App) -> DVec3 {
    app.world()
        .get::<MovementIntent>(played(app))
        .unwrap()
        .direction()
}

fn velocity(app: &App) -> DVec3 {
    app.world()
        .get::<Motion>(played(app))
        .unwrap()
        .velocity_metres_per_second()
}

fn view(app: &mut App) -> Transform {
    let world = app.world_mut();

    *world
        .query_filtered::<&Transform, With<Camera3d>>()
        .single(world)
        .unwrap()
}

fn assert_capture(app: &App, window: Entity, captured: bool) {
    let cursor = app.world().get::<CursorOptions>(window).unwrap();

    assert_eq!(cursor.visible, !captured);
    assert_eq!(
        cursor.grab_mode,
        if captured {
            CursorGrabMode::Locked
        } else {
            CursorGrabMode::None
        }
    );
}

#[test]
fn capture_requires_a_click_inside_discards_initial_motion_and_escape_releases_it() {
    let (mut app, window) = input_app();
    let before = view(&mut app);

    app.world_mut()
        .get_mut::<Window>(window)
        .unwrap()
        .set_cursor_position(None);

    frame(&mut app, &[], Vec2::splat(1000.0), true);

    assert_capture(&app, window, false);
    assert_eq!(view(&mut app), before);

    app.world_mut()
        .get_mut::<Window>(window)
        .unwrap()
        .set_cursor_position(Some(Vec2::new(100.0, 100.0)));

    frame(&mut app, &[], Vec2::splat(1000.0), true);

    assert_capture(&app, window, true);
    assert_eq!(view(&mut app), before);

    frame(&mut app, &[], Vec2::new(20.0, -10.0), false);

    let after = view(&mut app);

    assert!(after.forward().x > before.forward().x);
    assert!(after.forward().y > before.forward().y);

    frame(&mut app, &[KeyCode::Escape], Vec2::splat(500.0), false);

    assert_capture(&app, window, false);
    assert_eq!(view(&mut app), after);

    frame(&mut app, &[], Vec2::splat(500.0), false);

    assert_eq!(view(&mut app), after);
}

#[test]
fn wasd_uses_camera_yaw_in_the_same_frame() {
    for (yaw, key, expected) in [
        (0.0_f32, KeyCode::KeyW, DVec3::NEG_Z),
        (0.0, KeyCode::KeyS, DVec3::Z),
        (0.0, KeyCode::KeyA, DVec3::NEG_X),
        (0.0, KeyCode::KeyD, DVec3::X),
        (90.0, KeyCode::KeyW, DVec3::NEG_X),
        (90.0, KeyCode::KeyS, DVec3::X),
        (90.0, KeyCode::KeyA, DVec3::Z),
        (90.0, KeyCode::KeyD, DVec3::NEG_Z),
    ] {
        let (mut app, _) = movement_app();

        app.world_mut()
            .write_message(CameraLookRequested::new(yaw.to_radians(), 0.0));

        frame(&mut app, &[key], Vec2::ZERO, false);

        assert!(intent(&app).distance(expected) < 1e-6);
        assert!(velocity(&app).dot(expected) > 0.0);
        assert!(position(&app).y.abs() < 0.03);
    }
}

#[test]
fn diagonal_and_axial_movement_have_equal_speed_and_camera_follows() {
    let (mut axial, _) = movement_app();
    let (mut diagonal, _) = movement_app();
    let initial_view = view(&mut diagonal);
    let initial_position = position(&diagonal);

    for _ in 0..60 {
        frame(&mut axial, &[KeyCode::KeyW], Vec2::ZERO, false);
        frame(
            &mut diagonal,
            &[KeyCode::KeyW, KeyCode::KeyD],
            Vec2::ZERO,
            false,
        );
    }

    let axial_speed = velocity(&axial);
    let diagonal_speed = velocity(&diagonal);

    assert!((axial_speed.length() - diagonal_speed.length()).abs() < 1e-4);
    assert!((diagonal_speed.length() - 2.0).abs() < 0.02);
    assert!(diagonal_speed.x > 0.0 && diagonal_speed.z < 0.0);

    let after = view(&mut diagonal);
    let displacement = (position(&diagonal) - initial_position).as_vec3();

    assert!((after.translation - initial_view.translation).distance(displacement) < 1e-5);
    assert!(after.forward().distance(*initial_view.forward()) < 1e-6);
}

#[test]
fn simultaneous_mouse_look_changes_movement_direction_but_pitch_does_not() {
    let (mut app, _) = movement_app();

    frame(
        &mut app,
        &[KeyCode::KeyW],
        Vec2::new(-600.0, -10000.0),
        false,
    );

    assert!(intent(&app).distance(DVec3::NEG_X) < 1e-6);
    assert!(velocity(&app).x < 0.0 && velocity(&app).z.abs() < 1e-6);
    assert!(view(&mut app).forward().y.abs() > 0.1);

    frame(&mut app, &[KeyCode::KeyW], Vec2::new(0.0, 20000.0), false);

    assert!(intent(&app).distance(DVec3::NEG_X) < 1e-6);
    assert!(position(&app).y.abs() < 0.03);
}

#[test]
fn release_and_opposing_keys_clear_intention_without_erasing_velocity() {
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

    for _ in 0..60 {
        frame(&mut app, &[KeyCode::KeyW], Vec2::ZERO, false);
    }

    let before = velocity(&app).z.abs();

    frame(&mut app, &[], Vec2::ZERO, false);

    assert_eq!(intent(&app), DVec3::ZERO);
    assert!(velocity(&app).z.abs() > 0.0 && velocity(&app).z.abs() < before);

    frame(
        &mut app,
        &[KeyCode::KeyW, KeyCode::KeyS, KeyCode::KeyA, KeyCode::KeyD],
        Vec2::ZERO,
        false,
    );

    assert_eq!(intent(&app), DVec3::ZERO);
    assert_eq!(
        app.world()
            .get::<MovementIntent>(other)
            .unwrap()
            .direction(),
        DVec3::ZERO
    );
    assert_eq!(
        app.world()
            .get::<WorldPosition>(other)
            .unwrap()
            .coordinates()
            .x,
        5.0
    );
}

#[test]
fn focus_loss_and_escape_clear_input_and_require_a_new_click() {
    for lose_focus in [false, true] {
        let (mut app, window) = movement_app();

        for _ in 0..60 {
            frame(&mut app, &[KeyCode::KeyW], Vec2::ZERO, false);
        }

        if lose_focus {
            app.world_mut().get_mut::<Window>(window).unwrap().focused = false;
        }

        let keys = if lose_focus {
            vec![KeyCode::KeyW]
        } else {
            vec![KeyCode::KeyW, KeyCode::Escape]
        };

        frame(&mut app, &keys, Vec2::splat(500.0), false);

        assert_capture(&app, window, false);
        assert_eq!(intent(&app), DVec3::ZERO);
        assert!(velocity(&app).z.abs() > 0.0);

        let before = view(&mut app).rotation;

        app.world_mut().get_mut::<Window>(window).unwrap().focused = true;

        frame(&mut app, &[KeyCode::KeyW], Vec2::splat(500.0), false);

        assert_eq!(intent(&app), DVec3::ZERO);
        assert_eq!(view(&mut app).rotation, before);

        frame(&mut app, &[KeyCode::KeyW], Vec2::splat(500.0), true);

        assert_capture(&app, window, true);
        assert!(intent(&app).length() > 0.9);
        assert_eq!(view(&mut app).rotation, before);
    }
}
