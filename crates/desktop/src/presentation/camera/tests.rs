use application::PlayedCharacter;
use bevy::camera::{CameraProjection, RenderTargetInfo};
use bevy::prelude::*;
use simulation::{DVec3, WorldPosition};

use super::PlayerCameraPlugin;
use super::components::PlayerCamera;

const VIEWPORT_SIZE_PIXELS: UVec2 = UVec2::new(1280, 720);
const SCREEN_POSITION_TOLERANCE_PIXELS: f32 = 0.001;

fn camera_app() -> (App, Entity, Entity) {
    let mut app = App::new();
    app.add_plugins(PlayerCameraPlugin);

    let character = app.world_mut().spawn(WorldPosition::new(DVec3::ZERO)).id();

    app.insert_resource(PlayedCharacter(character));
    app.update();

    let world = app.world_mut();

    let camera = world
        .query_filtered::<Entity, With<PlayerCamera>>()
        .single(world)
        .unwrap();

    (app, character, camera)
}

fn update_projection(app: &mut App, entity: Entity) {
    // Use the real camera's projection, supplying viewport data headlessly.
    let clip_from_view = {
        let mut projection = app.world_mut().get_mut::<Projection>(entity).unwrap();

        let Projection::Perspective(projection) = &mut *projection else {
            panic!("the player camera should use a perspective projection");
        };

        projection.update(VIEWPORT_SIZE_PIXELS.x as f32, VIEWPORT_SIZE_PIXELS.y as f32);

        projection.get_clip_from_view()
    };

    let mut camera = app.world_mut().get_mut::<Camera>(entity).unwrap();

    camera.computed.target_info = Some(RenderTargetInfo {
        physical_size: VIEWPORT_SIZE_PIXELS,
        scale_factor: 1.0,
    });

    camera.computed.clip_from_view = clip_from_view;
}

fn screen_position(app: &App, entity: Entity, point: Vec3) -> Vec2 {
    let camera = app.world().get::<Camera>(entity).unwrap();
    let transform = app.world().get::<Transform>(entity).unwrap();

    camera
        .world_to_viewport(&GlobalTransform::from(*transform), point)
        .unwrap()
}

#[test]
fn spawned_player_camera_has_a_valid_vertical_field_of_view() {
    let (app, _, entity) = camera_app();

    let Projection::Perspective(projection) = app.world().get::<Projection>(entity).unwrap() else {
        panic!("the player camera should use a perspective projection");
    };

    assert!(
        projection.fov > 0.0 && projection.fov < std::f32::consts::PI,
        "vertical field of view must be between zero and pi radians; got {}",
        projection.fov
    );
}

#[test]
fn player_camera_keeps_the_view_upright_and_preserves_character_framing() {
    let (mut app, character, camera) = camera_app();
    update_projection(&mut app, camera);

    let mut previous = None;

    for position in [DVec3::ZERO, DVec3::new(10.0, 2.0, -5.0)] {
        *app.world_mut().get_mut::<WorldPosition>(character).unwrap() =
            WorldPosition::new(position);

        app.update();

        let feet = position.as_vec3();
        let screen = screen_position(&app, camera, feet);
        let above = screen_position(&app, camera, feet + Vec3::Y);
        let right = screen_position(&app, camera, feet + Vec3::X);

        assert!(
            above.y < screen.y,
            "the image must not be vertically inverted"
        );
        assert!(
            right.x > screen.x,
            "the image must not be horizontally mirrored"
        );
        assert!(screen.x > 0.0);
        assert!(screen.x < VIEWPORT_SIZE_PIXELS.x as f32 / 2.0);
        assert!(screen.y > 0.0);
        assert!(screen.y < VIEWPORT_SIZE_PIXELS.y as f32);

        if let Some(previous) = previous {
            assert!(screen.distance(previous) < SCREEN_POSITION_TOLERANCE_PIXELS);
        }

        previous = Some(screen);
    }
}

#[test]
fn look_requests_orbit_the_camera_without_changing_the_local_offset() {
    let (mut app, character, entity) = camera_app();
    let before = *app.world().get::<Transform>(entity).unwrap();

    app.world_mut()
        .write_message(super::CameraLookRequested::new(-0.4, 0.2));

    app.update();

    let transform = app.world().get::<Transform>(entity).unwrap();

    let position = app
        .world()
        .get::<WorldPosition>(character)
        .unwrap()
        .coordinates()
        .as_vec3();

    let pivot = position + super::settings::PIVOT_OFFSET_METRES;
    let local_offset = transform.rotation.inverse() * (transform.translation - pivot);

    assert!(transform.forward().x > before.forward().x);
    assert!(transform.forward().y > before.forward().y);

    assert!(local_offset.distance(super::settings::POSITION_OFFSET_METRES) < 0.0001);

    assert!(transform.up().dot(Vec3::Y) > 0.0);
}

#[test]
fn pitch_limits_keep_the_camera_above_the_flat_ground() {
    let (mut app, _, entity) = camera_app();

    for (delta, expected) in [
        (100.0, super::settings::MAX_PITCH_DEGREES),
        (-100.0, super::settings::MIN_PITCH_DEGREES),
    ] {
        app.world_mut()
            .write_message(super::CameraLookRequested::new(0.0, delta));

        app.update();

        let state = app.world().get::<PlayerCamera>(entity).unwrap();

        assert!((state.pitch_radians - expected.to_radians()).abs() < 0.0001);

        assert!(app.world().get::<Transform>(entity).unwrap().translation.y > 0.0);
    }
}

#[test]
fn a_complete_yaw_rotation_returns_to_the_same_view() {
    let (mut app, _, entity) = camera_app();
    let before = *app.world().get::<Transform>(entity).unwrap();

    app.world_mut()
        .write_message(super::CameraLookRequested::new(std::f32::consts::TAU, 0.0));

    app.update();

    let after = app.world().get::<Transform>(entity).unwrap();

    assert!(before.translation.distance(after.translation) < 0.0001);
    assert!(before.forward().distance(*after.forward()) < 0.0001);
}

#[test]
fn splitting_look_input_across_frames_produces_the_same_view() {
    let (mut single, _, single_camera) = camera_app();
    let (mut split, _, split_camera) = camera_app();

    single
        .world_mut()
        .write_message(super::CameraLookRequested::new(0.5, 0.2));

    single.update();

    for _ in 0..10 {
        split
            .world_mut()
            .write_message(super::CameraLookRequested::new(0.05, 0.02));

        split.update();
    }

    let single = single.world().get::<Transform>(single_camera).unwrap();

    let split = split.world().get::<Transform>(split_camera).unwrap();

    assert!(single.translation.distance(split.translation) < 0.0001);
    assert!(single.forward().distance(*split.forward()) < 0.0001);
}
