use bevy::prelude::*;
use my_world::rendering::{palette, spawn_mesh};

use super::super::{
    collision::CollisionPlayback,
    preview::{BodyView, Stage},
};
use super::experiment::{CUBE, CUBE_HALF_EXTENT_METRES, SPHERE, SPHERE_RADIUS_METRES};

const STAGE: Stage = Stage {
    camera_position_metres: Vec3::new(0.0, 3.5, 11.0),
    light_position_metres: Vec3::new(-3.0, 5.0, 5.0),
    light_intensity_lumens: 1_400_000.0,
    light_range_metres: 25.0,
};

pub(super) fn spawn(
    mut commands: Commands,
    playback: Res<CollisionPlayback>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let sphere = spawn_mesh(
        &mut commands,
        &mut meshes,
        &mut materials,
        Sphere::new(SPHERE_RADIUS_METRES as f32),
        StandardMaterial::from(palette::CYAN),
        Transform::from_translation(playback.current().position_metres(SPHERE).as_vec3()),
    );
    commands.entity(sphere).insert(BodyView(SPHERE));

    let cube_edge_metres = 2.0 * CUBE_HALF_EXTENT_METRES as f32;
    let cube = spawn_mesh(
        &mut commands,
        &mut meshes,
        &mut materials,
        Cuboid::from_size(Vec3::splat(cube_edge_metres)),
        StandardMaterial::from(palette::ORANGE),
        Transform::from_translation(playback.current().position_metres(CUBE).as_vec3()),
    );
    commands.entity(cube).insert(BodyView(CUBE));

    STAGE.spawn(&mut commands);
}
