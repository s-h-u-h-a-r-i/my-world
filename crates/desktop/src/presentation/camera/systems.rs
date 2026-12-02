use std::f32::consts::TAU;

use application::{PlayedCharacter, PlayerLookRequested};
use bevy::prelude::*;
use simulation::{LookIntent, WorldPosition};

use super::commands::CameraLookRequested;
use super::components::PlayerCamera;
use super::settings::*;

pub(super) fn spawn_player_camera(mut commands: Commands) {
    commands.spawn((
        Name::new("Player Camera"),
        PlayerCamera::default(),
        Camera3d::default(),
        Projection::Perspective(PerspectiveProjection {
            fov: VERTICAL_FIELD_OF_VIEW_DEGREES.to_radians(),
            ..default()
        }),
        Transform::IDENTITY,
    ));
}

pub(super) fn apply_look_requests(
    mut requests: MessageReader<CameraLookRequested>,
    mut cameras: Query<&mut PlayerCamera>,
    mut look_requests: MessageWriter<PlayerLookRequested>,
) {
    let Ok(mut camera) = cameras.single_mut() else {
        requests.clear();
        return;
    };

    let mut changed = false;

    for request in requests.read() {
        camera.yaw_radians = (camera.yaw_radians + request.yaw_delta_radians).rem_euclid(TAU);
        camera.pitch_radians = (camera.pitch_radians + request.pitch_delta_radians).clamp(
            MIN_PITCH_DEGREES.to_radians(),
            MAX_PITCH_DEGREES.to_radians(),
        );
        changed = true;
    }

    if changed {
        look_requests.write(PlayerLookRequested(LookIntent::from_yaw_radians(
            f64::from(camera.yaw_radians),
        )));
    }
}

pub(super) fn update_player_camera_transform(
    played: Option<Res<PlayedCharacter>>,
    characters: Query<&WorldPosition>,
    mut cameras: Query<(&PlayerCamera, &mut Transform)>,
) {
    let Some(played) = played else {
        return;
    };

    let Ok(position) = characters.get(played.0) else {
        return;
    };

    let Ok((camera, mut transform)) = cameras.single_mut() else {
        return;
    };

    *transform = player_camera_transform(position.coordinates().as_vec3(), camera);
}

pub(super) fn player_camera_transform(
    character_position: Vec3,
    camera: &PlayerCamera,
) -> Transform {
    let rotation = Quat::from_euler(EulerRot::YXZ, camera.yaw_radians, camera.pitch_radians, 0.0);

    Transform {
        translation: character_position + PIVOT_OFFSET_METRES + rotation * POSITION_OFFSET_METRES,
        rotation,
        ..default()
    }
}
