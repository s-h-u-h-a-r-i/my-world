use bevy::prelude::*;
use simulation::GroundPosition;

use super::components::CharacterVisual;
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

    let visual = CharacterVisual {
        origin_height_metres: HEIGHT_METRES / 2.0,
    };

    let transform = Transform::from_xyz(
        STARTING_POSITION.x,
        visual.origin_height_metres,
        STARTING_POSITION.z,
    );

    commands.spawn((
        Name::new("Character"),
        STARTING_POSITION,
        visual,
        Mesh3d(mesh),
        MeshMaterial3d(material),
        transform,
    ));
}

pub(super) fn update_character_transforms(
    mut characters: Query<(&GroundPosition, &CharacterVisual, &mut Transform)>,
) {
    for (position, visual, mut transform) in &mut characters {
        transform.translation = Vec3::new(position.x, visual.origin_height_metres, position.z);
    }
}
