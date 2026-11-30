use bevy::prelude::*;

use super::settings::{CHARACTER, HEIGHT_METRES, RADIUS_METRES, ROUGHNESS, STARTING_POSITION};

pub(super) fn spawn_character(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let cylinder_length = HEIGHT_METRES - 2.0 * RADIUS_METRES;

    let mesh = meshes.add(Capsule3d::new(RADIUS_METRES, cylinder_length));

    let material = materials.add(StandardMaterial {
        base_color: CHARACTER,
        perceptual_roughness: ROUGHNESS,
        ..default()
    });

    let transform = Transform::from_xyz(
        STARTING_POSITION.x,
        HEIGHT_METRES / 2.0,
        STARTING_POSITION.z,
    );

    commands.spawn((
        Name::new("Character"),
        STARTING_POSITION,
        Mesh3d(mesh),
        MeshMaterial3d(material),
        transform,
    ));
}
