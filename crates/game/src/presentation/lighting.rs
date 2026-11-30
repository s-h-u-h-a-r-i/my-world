use bevy::prelude::*;

const SUN: Color = palette::WHITE;
const SUN_ILLUMINANCE_LUX: f32 = 10_000.0;
const SUN_DIRECTION: Vec3 = Vec3::new(-1.0, -2.0, -1.0);

pub(super) fn spawn_lighting(mut commands: Commands) {
    commands.spawn((
        Name::new("Sun"),
        DirectionalLight {
            color: SUN,
            illuminance: SUN_ILLUMINANCE_LUX,
            ..default()
        },
        Transform::IDENTITY.looking_to(SUN_DIRECTION, Vec3::Y),
    ));
}
