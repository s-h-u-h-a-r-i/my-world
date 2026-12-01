use bevy::prelude::*;
use simulation::{Character, WorldPosition};

use super::components::CharacterVisual;
use super::resources::CharacterAssets;
use super::settings::*;

pub(super) fn create_character_assets(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    // Capsule length excludes its two rounded ends.
    let cylinder_length = HEIGHT_METRES - 2.0 * RADIUS_METRES;

    let mesh = meshes.add(Capsule3d::new(RADIUS_METRES, cylinder_length));

    let material = materials.add(StandardMaterial {
        base_color: CHARACTER,
        perceptual_roughness: ROUGHNESS,
        ..default()
    });

    commands.insert_resource(CharacterAssets { mesh, material });
}

pub(super) fn add_character_visuals(
    mut commands: Commands,
    assets: Res<CharacterAssets>,
    characters: Query<(Entity, &WorldPosition), (With<Character>, Without<CharacterVisual>)>,
) {
    for (entity, position) in &characters {
        let visual = CharacterVisual {
            origin_height_metres: HEIGHT_METRES / 2.0,
        };

        let mut translation = position.coordinates().as_vec3();
        translation.y += visual.origin_height_metres;

        commands.entity(entity).insert((
            Name::new("Character"),
            visual,
            Mesh3d(assets.mesh.clone()),
            MeshMaterial3d(assets.material.clone()),
            Transform::from_translation(translation),
        ));
    }
}

pub(super) fn update_character_transforms(
    mut characters: Query<(&WorldPosition, &CharacterVisual, &mut Transform)>,
) {
    for (position, visual, mut transform) in &mut characters {
        let mut translation = position.coordinates().as_vec3();
        translation.y += visual.origin_height_metres;

        transform.translation = translation;
    }
}
