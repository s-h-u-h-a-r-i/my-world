use bevy::prelude::*;
use my_world::rendering::{palette, spawn_sphere};

use super::experiment::{CollisionExperiment, SPHERE_RADIUS_METRES};

const SPHERE_COLOURS: [Color; 2] = [palette::CYAN, palette::ORANGE];
const SPHERE_ROUGHNESS: f32 = 0.5;
const CAMERA_POSITION_METRES: Vec3 = Vec3::new(0.0, 3.0, 13.0);
const LIGHT_POSITION_METRES: Vec3 = Vec3::new(-3.0, 5.0, 6.0);
const LIGHT_INTENSITY_LUMENS: f32 = 1_800_000.0;
const LIGHT_RANGE_METRES: f32 = 30.0;

#[derive(Component)]
pub(super) struct SphereView {
    pub(super) body_index: usize,
}

pub(super) fn spawn(
    mut commands: Commands,
    experiment: Res<CollisionExperiment>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    for (body_index, (body, colour)) in experiment.bodies().iter().zip(SPHERE_COLOURS).enumerate() {
        let entity = spawn_sphere(
            &mut commands,
            &mut meshes,
            &mut materials,
            Sphere::new(SPHERE_RADIUS_METRES as f32),
            StandardMaterial {
                base_color: colour,
                perceptual_roughness: SPHERE_ROUGHNESS,
                ..default()
            },
            Transform::from_translation(body.motion().position_metres().as_vec3()),
        );
        commands.entity(entity).insert(SphereView { body_index });
    }

    commands.spawn((
        Camera3d::default(),
        Transform::from_translation(CAMERA_POSITION_METRES).looking_at(Vec3::ZERO, Vec3::Y),
    ));
    commands.spawn((
        PointLight {
            intensity: LIGHT_INTENSITY_LUMENS,
            range: LIGHT_RANGE_METRES,
            ..default()
        },
        Transform::from_translation(LIGHT_POSITION_METRES),
    ));
}

pub(super) fn sync(
    experiment: Res<CollisionExperiment>,
    mut views: Query<(&SphereView, &mut Transform)>,
) {
    if !experiment.is_changed() {
        return;
    }

    for (view, mut transform) in &mut views {
        transform.translation = experiment.bodies()[view.body_index]
            .motion()
            .position_metres()
            .as_vec3();
    }
}
