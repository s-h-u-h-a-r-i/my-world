use bevy::prelude::*;
use my_world::rendering::{palette, spawn_mesh};

use super::experiment::{Body, CUBE_HALF_EXTENT_METRES, Experiment, SPHERE_RADIUS_METRES};

const CAMERA_POSITION_METRES: Vec3 = Vec3::new(0.0, 3.5, 11.0);
const LIGHT_POSITION_METRES: Vec3 = Vec3::new(-3.0, 5.0, 5.0);
const LIGHT_INTENSITY_LUMENS: f32 = 1_400_000.0;
const LIGHT_RANGE_METRES: f32 = 25.0;

#[derive(Component)]
pub(super) struct BodyView(pub(super) Body);

pub(super) fn spawn(
    mut commands: Commands,
    experiment: Res<Experiment>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let sphere = spawn_mesh(
        &mut commands,
        &mut meshes,
        &mut materials,
        Sphere::new(SPHERE_RADIUS_METRES as f32),
        StandardMaterial::from(palette::CYAN),
        Transform::from_translation(experiment.position_metres(Body::Sphere).as_vec3()),
    );
    commands.entity(sphere).insert(BodyView(Body::Sphere));

    let cube_edge_metres = 2.0 * CUBE_HALF_EXTENT_METRES as f32;
    let cube = spawn_mesh(
        &mut commands,
        &mut meshes,
        &mut materials,
        Cuboid::from_size(Vec3::splat(cube_edge_metres)),
        StandardMaterial::from(palette::ORANGE),
        Transform::from_translation(experiment.position_metres(Body::Cube).as_vec3()),
    );
    commands.entity(cube).insert(BodyView(Body::Cube));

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

pub(super) fn sync(experiment: Res<Experiment>, mut views: Query<(&BodyView, &mut Transform)>) {
    if !experiment.is_changed() {
        return;
    }

    for (view, mut transform) in &mut views {
        transform.translation = experiment.position_metres(view.0).as_vec3();
    }
}
