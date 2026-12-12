use std::time::Duration;

use bevy::math::DVec3;
use simulation::physics::contact::{Collider, ConvexGeometry, Restitution};

use super::super::{
    collision::{Collision, CollisionPlayback, Participant},
    initial_conditions::authored_body,
    playback::Playback,
};

pub(super) const SPHERE: Participant = Participant::First;
pub(super) const CUBE: Participant = Participant::Second;
pub(super) const SPHERE_RADIUS_METRES: f64 = 0.75;
pub(super) const CUBE_HALF_EXTENT_METRES: f64 = 1.0;
pub(super) const STEP_INTERVAL: Duration = Duration::from_millis(20);

const BODY_MASS_KG: f64 = 2.0;
const INITIAL_SPHERE_X_METRES: f64 = -3.75;
const INCOMING_SPEED_METRES_PER_SECOND: f64 = 2.0;
const PLAYBACK_STEPS: usize = 100;
const RESTITUTION: Restitution = Restitution::PERFECTLY_ELASTIC;

/// A sphere hits an equal-mass cube in the centre of its face; neither body spins.
pub(super) fn playback() -> CollisionPlayback {
    let sphere = authored_body(
        BODY_MASS_KG,
        DVec3::X * INITIAL_SPHERE_X_METRES,
        DVec3::X * INCOMING_SPEED_METRES_PER_SECOND,
    );
    let cube = authored_body(BODY_MASS_KG, DVec3::ZERO, DVec3::ZERO);
    let sphere_collider =
        Collider::new(ConvexGeometry::sphere(SPHERE_RADIUS_METRES).expect("valid sphere radius"));
    let cube_collider = Collider::new(
        ConvexGeometry::cuboid(DVec3::splat(CUBE_HALF_EXTENT_METRES))
            .expect("valid cube half extents"),
    );
    let collision = Collision::new(
        [sphere, cube],
        [sphere_collider, cube_collider],
        RESTITUTION,
    );
    Playback::new(collision, PLAYBACK_STEPS, Collision::advance)
}
