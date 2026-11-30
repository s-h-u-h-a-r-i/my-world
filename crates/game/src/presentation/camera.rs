use bevy::prelude::*;

const CAMERA_POSITION_METRES: Vec3 = Vec3::new(18.0, 18.0, 24.0);
const CAMERA_TARGET_METRES: Vec3 = Vec3::ZERO;

pub(super) fn spawn_camera(mut commands: Commands) {
    commands.spawn((
        Name::new("Main Camera"),
        Camera3d::default(),
        Transform::from_translation(CAMERA_POSITION_METRES)
            .looking_at(CAMERA_TARGET_METRES, Vec3::Y),
    ));
}
