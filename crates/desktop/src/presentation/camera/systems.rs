use std::f32::consts::TAU;

use application::PlayedCharacter;
use bevy::prelude::*;
use simulation::WorldPosition;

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
) {
    for request in requests.read() {
        for mut camera in &mut cameras {
            camera.yaw_radians = (camera.yaw_radians + request.yaw_delta_radians).rem_euclid(TAU);
            camera.pitch_radians = (camera.pitch_radians + request.pitch_delta_radians).clamp(
                MIN_PITCH_DEGREES.to_radians(),
                MAX_PITCH_DEGREES.to_radians(),
            );
        }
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
