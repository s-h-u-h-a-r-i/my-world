use std::f32::consts::FRAC_PI_2;

use bevy::prelude::*;
use simulation::{BodyFacing, Character, CharacterBody, WorldPosition};

use super::components::{CharacterVisual, FacingIndicator};
use super::resources::CharacterAssets;
use super::settings::*;

pub(super) fn create_character_assets(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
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
        meshes: Default::default(),
        material,
        facing_indicator_mesh,
        facing_indicator_material,
    });
}

pub(super) fn add_character_visuals(
    mut commands: Commands,
    mut assets: ResMut<CharacterAssets>,
    mut meshes: ResMut<Assets<Mesh>>,
    characters: Query<
        (Entity, &WorldPosition, &BodyFacing, &CharacterBody),
        (With<Character>, Without<CharacterVisual>),
    >,
) {
    for (entity, position, facing, body) in &characters {
        let key = (
            body.radius_metres().to_bits(),
            body.height_metres().to_bits(),
        );
        let mesh = assets
            .meshes
            .entry(key)
            .or_insert_with(|| {
                meshes.add(Capsule3d::new(
                    body.radius_metres(),
                    body.height_metres() - 2.0 * body.radius_metres(),
                ))
            })
            .clone();

        let visual = CharacterVisual {
            origin_height_metres: body.height_metres() / 2.0,
        };

        let mut translation = position.coordinates().as_vec3();
        translation.y += visual.origin_height_metres;

        commands
            .entity(entity)
            .insert((
                Name::new("Character"),
                visual,
                Mesh3d(mesh.clone()),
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
                            body.height_metres() / 2.0 + FACING_INDICATOR_CLEARANCE_METRES,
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
