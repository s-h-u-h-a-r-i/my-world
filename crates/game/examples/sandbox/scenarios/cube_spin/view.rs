use bevy::prelude::*;
use my_world::rendering::{palette, spawn_mesh};

use super::{
    super::{playback::Playback, preview::Stage},
    experiment::{CUBE_EDGE_METRES, Experiment},
};

const STAGE: Stage = Stage {
    camera_position_metres: Vec3::new(2.0, 3.5, 9.0),
    light_position_metres: Vec3::new(-3.0, 5.0, 5.0),
    light_intensity_lumens: 1_400_000.0,
    light_range_metres: 25.0,
};

#[derive(Component)]
pub(super) struct CubeView;

pub(super) fn spawn(
    mut commands: Commands,
    playback: Res<Playback<Experiment>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let cube = spawn_mesh(
        &mut commands,
        &mut meshes,
        &mut materials,
        Cuboid::from_size(Vec3::splat(CUBE_EDGE_METRES as f32)),
        StandardMaterial::from(palette::ORANGE),
        pose(playback.current()),
    );
    commands.entity(cube).insert(CubeView);
    STAGE.spawn(&mut commands);
}

pub(super) fn sync(
    playback: Res<Playback<Experiment>>,
    mut cube: Single<&mut Transform, With<CubeView>>,
) {
    if playback.is_changed() {
        **cube = pose(playback.current());
    }
}

fn pose(experiment: &Experiment) -> Transform {
    Transform::from_translation(experiment.position_metres().as_vec3())
        .with_rotation(experiment.orientation().quaternion().as_quat())
}
