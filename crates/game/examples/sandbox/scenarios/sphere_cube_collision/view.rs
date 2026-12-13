use bevy::prelude::*;
use my_world::rendering::palette;

use super::super::{
    collision::{Collision, view::spawn_body},
    stage::{Stage, StageLight},
};
use super::experiment::{CUBE, CUBE_HALF_EXTENT_METRES, SPHERE, SPHERE_RADIUS_METRES};
use crate::playback::Playback;

const STAGE: Stage = Stage {
    camera_position_metres: Vec3::new(0.0, 3.5, 11.0),
    light: StageLight::CUBE_SCENE,
};

pub(super) fn spawn(
    mut commands: Commands,
    playback: Res<Playback<Collision>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    spawn_body(
        &mut commands,
        &mut meshes,
        &mut materials,
        playback.current(),
        SPHERE,
        Sphere::new(SPHERE_RADIUS_METRES as f32),
        StandardMaterial::from(palette::CYAN),
    );

    let cube_edge_metres = 2.0 * CUBE_HALF_EXTENT_METRES as f32;
    spawn_body(
        &mut commands,
        &mut meshes,
        &mut materials,
        playback.current(),
        CUBE,
        Cuboid::from_size(Vec3::splat(cube_edge_metres)),
        StandardMaterial::from(palette::ORANGE),
    );

    STAGE.spawn(&mut commands);
}
