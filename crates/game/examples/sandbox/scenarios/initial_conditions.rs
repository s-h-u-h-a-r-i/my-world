use bevy::math::DVec3;
use bevy::prelude::{ContextExt, Result};
use simulation::physics::rigid_bodies::{LinearMotion, RigidBodyState};

pub(super) fn authored_body(
    mass_kg: f64,
    position_metres: DVec3,
    velocity_metres_per_second: DVec3,
) -> Result<RigidBodyState> {
    let motion = LinearMotion::new(position_metres, velocity_metres_per_second)
        .context("could not set initial body motion")?;
    RigidBodyState::new(mass_kg, motion).context("could not set initial body mass")
}
