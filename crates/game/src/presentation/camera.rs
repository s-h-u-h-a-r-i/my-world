use bevy::prelude::*;

pub(super) fn spawn_camera(mut commands: Commands) {
    commands.spawn((
        Name::new("Main Camera"),
        Camera3d::default(),
        Transform::from_xyz(18.0, 18.0, 24.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));
}
