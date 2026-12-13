use bevy::prelude::*;
use my_world::rendering::spawn_mesh;

use super::{Collision, Participant};
use crate::playback::Playback;

#[derive(Component)]
pub(in crate::scenarios) struct BodyView(Participant);

pub(in crate::scenarios) fn spawn_body(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    collision: &Collision,
    participant: Participant,
    mesh: impl Into<Mesh>,
    material: StandardMaterial,
) {
    let entity = spawn_mesh(
        commands,
        meshes,
        materials,
        mesh,
        material,
        Transform::from_translation(translation(collision, participant)),
    );
    commands.entity(entity).insert(BodyView(participant));
}

pub(in crate::scenarios) fn sync(
    playback: Res<Playback<Collision>>,
    mut views: Query<(&BodyView, &mut Transform)>,
) {
    if !playback.is_changed() {
        return;
    }

    for (view, mut transform) in &mut views {
        transform.translation = translation(playback.current(), view.0);
    }
}

fn translation(collision: &Collision, participant: Participant) -> Vec3 {
    collision.position_metres(participant).as_vec3()
}

#[cfg(test)]
pub(in crate::scenarios) fn visible_positions(app: &mut App) -> [Vec3; 2] {
    let world = app.world_mut();
    let mut query = world.query::<(&BodyView, &Mesh3d, &Transform)>();
    let mut positions = [None; 2];
    for (view, _, transform) in query.iter(world) {
        assert!(
            positions[view.0 as usize]
                .replace(transform.translation)
                .is_none()
        );
    }
    positions.map(|position| position.expect("each participant must have a mesh"))
}
