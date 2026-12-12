use bevy::prelude::*;
use my_world::rendering::{palette, spawn_mesh};

use super::super::{
    collision::{CollisionPlayback, Participant},
    preview::{BodyView, Stage},
};
use super::experiment::SPHERE_RADIUS_METRES;

const SPHERE_COLOURS: [Color; 2] = [palette::CYAN, palette::ORANGE];
const SPHERE_ROUGHNESS: f32 = 0.5;
const STAGE: Stage = Stage {
    camera_position_metres: Vec3::new(0.0, 3.0, 13.0),
    light_position_metres: Vec3::new(-3.0, 5.0, 6.0),
    light_intensity_lumens: 1_800_000.0,
    light_range_metres: 30.0,
};

pub(super) fn spawn(
    mut commands: Commands,
    playback: Res<CollisionPlayback>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    for (participant, colour) in Participant::ALL.into_iter().zip(SPHERE_COLOURS) {
        let entity = spawn_mesh(
            &mut commands,
            &mut meshes,
            &mut materials,
            Sphere::new(SPHERE_RADIUS_METRES as f32),
            StandardMaterial {
                base_color: colour,
                perceptual_roughness: SPHERE_ROUGHNESS,
                ..default()
            },
            Transform::from_translation(playback.current().position_metres(participant).as_vec3()),
        );
        commands.entity(entity).insert(BodyView(participant));
    }

    STAGE.spawn(&mut commands);
}
