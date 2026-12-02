use std::f32::consts::FRAC_PI_2;

use bevy::prelude::*;
use simulation::{BodyFacing, Character, WorldPosition};

use super::components::{CharacterVisual, FacingIndicator};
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

    let facing_indicator_mesh = meshes.add(Cone::new(
        FACING_INDICATOR_RADIUS_METRES,
        FACING_INDICATOR_LENGTH_METRES,
    ));
    let facing_indicator_material = materials.add(StandardMaterial {
        base_color: FACING_INDICATOR,
        unlit: true,
        ..default()
    });

    commands.insert_resource(CharacterAssets {
        mesh,
        material,
        facing_indicator_mesh,
        facing_indicator_material,
    });
}

pub(super) fn add_character_visuals(
    mut commands: Commands,
    assets: Res<CharacterAssets>,
    characters: Query<
        (Entity, &WorldPosition, &BodyFacing),
        (With<Character>, Without<CharacterVisual>),
    >,
) {
    for (entity, position, facing) in &characters {
        let visual = CharacterVisual {
            origin_height_metres: HEIGHT_METRES / 2.0,
        };

        let mut translation = position.coordinates().as_vec3();
        translation.y += visual.origin_height_metres;

        commands
            .entity(entity)
            .insert((
                Name::new("Character"),
                visual,
                Mesh3d(assets.mesh.clone()),
                MeshMaterial3d(assets.material.clone()),
                Transform {
                    translation,
                    rotation: Quat::from_rotation_y(facing.yaw_radians() as f32),
                    ..default()
                },
            ))
            .with_children(|parent| {
                parent.spawn((
                    Name::new("Facing Indicator"),
                    FacingIndicator,
                    Mesh3d(assets.facing_indicator_mesh.clone()),
                    MeshMaterial3d(assets.facing_indicator_material.clone()),
                    Transform {
                        translation: Vec3::new(
                            0.0,
                            HEIGHT_METRES / 2.0 + FACING_INDICATOR_CLEARANCE_METRES,
                            -FACING_INDICATOR_LENGTH_METRES / 2.0,
                        ),
                        rotation: Quat::from_rotation_x(-FRAC_PI_2),
                        ..default()
                    },
                ));
            });
    }
}

pub(super) fn update_character_transforms(
    mut characters: Query<(
        &WorldPosition,
        &BodyFacing,
        &CharacterVisual,
        &mut Transform,
    )>,
) {
    for (position, facing, visual, mut transform) in &mut characters {
        let mut translation = position.coordinates().as_vec3();
        translation.y += visual.origin_height_metres;

        transform.translation = translation;
        transform.rotation = Quat::from_rotation_y(facing.yaw_radians() as f32);
    }
}
