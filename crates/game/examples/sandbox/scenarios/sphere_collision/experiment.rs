use bevy::math::DVec3;
use bevy::prelude::{ContextExt, Result};
use simulation::physics::contact::{Collider, ConvexGeometry, Restitution};

use super::super::{collision::Collision, initial_conditions::authored_body};

pub(super) const SPHERE_RADIUS_METRES: f64 = 1.0;

const SPHERE_MASS_KG: f64 = 2.0;
const INITIAL_OFFSET_METRES: f64 = 3.0;
const APPROACH_SPEED_METRES_PER_SECOND: f64 = 2.0;
const RESTITUTION: Restitution = Restitution::PERFECTLY_ELASTIC;

/// Two equal spheres approach head-on and exchange velocities in a force-free step model.
pub(super) fn initial() -> Result<Collision> {
    let offset = DVec3::X * INITIAL_OFFSET_METRES;
    let velocity = DVec3::X * APPROACH_SPEED_METRES_PER_SECOND;
    let collider = Collider::new(
        ConvexGeometry::sphere(SPHERE_RADIUS_METRES).context("could not create sphere geometry")?,
    );
    Ok(Collision::new(
        [
            authored_body(SPHERE_MASS_KG, -offset, velocity)
                .context("could not initialize the first sphere")?,
            authored_body(SPHERE_MASS_KG, offset, -velocity)
                .context("could not initialize the second sphere")?,
        ],
        [collider; 2],
        RESTITUTION,
    ))
}
