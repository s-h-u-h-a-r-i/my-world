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
    // Use the projection spawned by the real plugin. Only viewport data is
    // supplied here, replacing the renderer's camera update in this headless test.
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

        // Screen Y increases downwards: an elevated point must appear higher.
        assert!(
            above.y < screen.y,
            "the image must not be vertically inverted"
        );
        assert!(
            right.x > screen.x,
            "the image must not be horizontally mirrored"
        );
        assert!(screen.x > 0.0 && screen.x < VIEWPORT_SIZE_PIXELS.x as f32 / 2.0);
        assert!(screen.y > 0.0 && screen.y < VIEWPORT_SIZE_PIXELS.y as f32);

        if let Some(previous) = previous {
            assert!(screen.distance(previous) < SCREEN_POSITION_TOLERANCE_PIXELS);
        }
        previous = Some(screen);
    }
}
