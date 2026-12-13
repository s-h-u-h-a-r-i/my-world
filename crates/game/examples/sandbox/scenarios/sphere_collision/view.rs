use bevy::prelude::*;
use my_world::rendering::palette;

use super::super::{
    collision::{Collision, Participant, view::spawn_body},
    stage::{Stage, StageLight},
};
use super::experiment::SPHERE_RADIUS_METRES;
use crate::playback::Playback;

const SPHERE_COLOURS: [Color; 2] = [palette::CYAN, palette::ORANGE];
const SPHERE_ROUGHNESS: f32 = 0.5;
const STAGE: Stage = Stage {
    camera_position_metres: Vec3::new(0.0, 3.0, 13.0),
    light: StageLight {
        position_metres: Vec3::new(-3.0, 5.0, 6.0),
        intensity_lumens: 1_800_000.0,
        range_metres: 30.0,
    },
};

pub(super) fn spawn(
    mut commands: Commands,
    playback: Res<Playback<Collision>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    for (participant, colour) in Participant::ALL.into_iter().zip(SPHERE_COLOURS) {
        spawn_body(
            &mut commands,
            &mut meshes,
            &mut materials,
            playback.current(),
            participant,
            Sphere::new(SPHERE_RADIUS_METRES as f32),
            StandardMaterial {
                base_color: colour,
                perceptual_roughness: SPHERE_ROUGHNESS,
                ..default()
            },
        );
    }

    STAGE.spawn(&mut commands);
}
