use bevy_ecs::prelude::{Query, Res};
use bevy_time::{Fixed, Time};

use super::Locomotion;
use crate::GroundPosition;

pub(super) fn walk_to_destination(
    time: Res<Time<Fixed>>,
    mut walkers: Query<(&mut GroundPosition, &mut Locomotion)>,
) {
    for (mut position, mut locomotion) in &mut walkers {
        let Some(destination) = locomotion.destination else {
            continue;
        };

        let delta_x = destination.x - position.x;
        let delta_z = destination.z - position.z;
        let remaining_distance = delta_x.hypot(delta_z);
        let available_distance = locomotion.walking_speed * time.delta_secs();

        if remaining_distance <= available_distance {
            *position = destination;
            locomotion.destination = None;
            continue;
        }

        let fraction = available_distance / remaining_distance;

        position.x += delta_x * fraction;
        position.z += delta_z * fraction;
    }
}
