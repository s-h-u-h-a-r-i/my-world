use glam::DVec3;
use simulation::physics::{
    contact::{Collider, ConvexGeometry},
    rigid_bodies::{LinearMotion, RigidBodyState},
};

pub(super) mod earth;

pub(super) fn body(
    mass_kg: f64,
    position_metres: DVec3,
    velocity_metres_per_second: DVec3,
) -> RigidBodyState {
    let motion = LinearMotion::new(position_metres, velocity_metres_per_second).unwrap();
    RigidBodyState::new(mass_kg, motion).unwrap()
}

pub(super) fn sphere(radius_metres: f64) -> Collider {
    Collider::new(ConvexGeometry::sphere(radius_metres).unwrap())
}
