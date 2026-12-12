use bevy::math::DVec3;
use simulation::physics::rigid_bodies::{LinearMotion, RigidBodyState};

pub(super) fn authored_body(
    mass_kg: f64,
    position_metres: DVec3,
    velocity_metres_per_second: DVec3,
) -> RigidBodyState {
    let motion = LinearMotion::new(position_metres, velocity_metres_per_second)
        .expect("sandbox scenario must supply finite initial motion");
    RigidBodyState::new(mass_kg, motion)
        .expect("sandbox scenario must supply a positive finite mass")
}
