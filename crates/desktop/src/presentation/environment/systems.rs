use bevy::prelude::*;

use super::settings::*;

pub(super) fn spawn_ground(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let mesh = meshes.add(
        Plane3d::default()
            .mesh()
            .size(GROUND_WIDTH_METRES, GROUND_DEPTH_METRES),
    );

    let material = materials.add(StandardMaterial {
        base_color: GROUND,
        perceptual_roughness: GROUND_ROUGHNESS,
        ..default()
    });

    commands.spawn((
        Name::new("Ground"),
        Mesh3d(mesh),
        MeshMaterial3d(material),
        Transform::IDENTITY,
    ));
}

pub(super) fn spawn_lighting(mut commands: Commands) {
    commands.spawn((
        Name::new("Sun"),
        DirectionalLight {
            color: SUN,
            illuminance: SUN_ILLUMINANCE_LUX,
            shadow_maps_enabled: true,
            ..default()
        },
        Transform::IDENTITY.looking_to(SUN_DIRECTION, Vec3::Y),
    ));
}
