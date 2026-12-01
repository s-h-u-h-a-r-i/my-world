use application::PlayedCharacter;
use bevy::prelude::*;
use simulation::WorldPosition;

use super::components::PlayerCamera;
use super::settings::*;

pub(super) fn spawn_player_camera(mut commands: Commands) {
    commands.spawn((
        Name::new("Player Camera"),
        PlayerCamera,
        Camera3d::default(),
        Projection::Perspective(PerspectiveProjection {
            fov: VERTICAL_FIELD_OF_VIEW_DEGREES.to_radians(),
            ..default()
        }),
        Transform::IDENTITY,
    ));
}

pub(super) fn update_player_camera_transform(
    played: Option<Res<PlayedCharacter>>,
    characters: Query<&WorldPosition>,
    mut cameras: Query<&mut Transform, With<PlayerCamera>>,
) {
    let Some(played) = played else {
        return;
    };

    let Ok(position) = characters.get(played.0) else {
        return;
    };

    let Ok(mut transform) = cameras.single_mut() else {
        return;
    };

    *transform = player_camera_transform(position.coordinates().as_vec3());
}

pub(super) fn player_camera_transform(character_position: Vec3) -> Transform {
    Transform {
        translation: character_position + POSITION_OFFSET_METRES,
        rotation: Quat::from_rotation_x(PITCH_DEGREES.to_radians()),
        ..default()
    }
}
