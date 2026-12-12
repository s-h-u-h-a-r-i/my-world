use std::time::Duration;

use bevy::math::DVec3;
use simulation::physics::contact::{Collider, ConvexGeometry, Restitution};

use super::super::{
    collision::{Collision, CollisionPlayback},
    initial_conditions::authored_body,
    playback::Playback,
};

pub(super) const SPHERE_RADIUS_METRES: f64 = 1.0;
pub(super) const STEP_INTERVAL: Duration = Duration::from_millis(10);

const SPHERE_MASS_KG: f64 = 2.0;
const INITIAL_OFFSET_METRES: f64 = 3.0;
const APPROACH_SPEED_METRES_PER_SECOND: f64 = 2.0;
const PLAYBACK_STEPS: usize = 150;
const RESTITUTION: Restitution = Restitution::PERFECTLY_ELASTIC;

/// Two equal spheres approach head-on and exchange velocities in a force-free step model.
pub(super) fn playback() -> CollisionPlayback {
    let offset = DVec3::X * INITIAL_OFFSET_METRES;
    let velocity = DVec3::X * APPROACH_SPEED_METRES_PER_SECOND;
    let collider =
        Collider::new(ConvexGeometry::sphere(SPHERE_RADIUS_METRES).expect("valid scenario radius"));
    let collision = Collision::new(
        [
            authored_body(SPHERE_MASS_KG, -offset, velocity),
            authored_body(SPHERE_MASS_KG, offset, -velocity),
        ],
        [collider; 2],
        RESTITUTION,
    );
    Playback::new(collision, PLAYBACK_STEPS, Collision::advance)
}
