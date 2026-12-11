use std::time::Duration;

use bevy::{math::DVec3, prelude::Resource};
use simulation::physics::{
    contact::{Collider, ConvexGeometry, PairStepError, Restitution, advance_pair},
    rigid_bodies::{LinearMotion, RigidBodyState},
};

pub(super) const SPHERE_RADIUS_METRES: f64 = 0.75;
pub(super) const CUBE_HALF_EXTENT_METRES: f64 = 1.0;
pub(super) const STEP_INTERVAL: Duration = Duration::from_millis(20);

const BODY_MASS_KG: f64 = 2.0;
const INITIAL_SPHERE_X_METRES: f64 = -3.75;
const INCOMING_SPEED_METRES_PER_SECOND: f64 = 2.0;
const PLAYBACK_STEPS: usize = 100;
const RESTITUTION: Restitution = Restitution::PERFECTLY_ELASTIC;

#[derive(Clone, Copy)]
pub(super) enum Body {
    Sphere,
    Cube,
}

#[derive(Resource)]
pub(super) struct Experiment {
    sphere: RigidBodyState,
    cube: RigidBodyState,
    sphere_collider: Collider,
    cube_collider: Collider,
    completed_steps: usize,
}

impl Default for Experiment {
    fn default() -> Self {
        Self {
            sphere: body(
                DVec3::X * INITIAL_SPHERE_X_METRES,
                DVec3::X * INCOMING_SPEED_METRES_PER_SECOND,
            ),
            cube: body(DVec3::ZERO, DVec3::ZERO),
            sphere_collider: Collider::new(
                ConvexGeometry::sphere(SPHERE_RADIUS_METRES).expect("valid sphere radius"),
            ),
            cube_collider: Collider::new(
                ConvexGeometry::cuboid(DVec3::splat(CUBE_HALF_EXTENT_METRES))
                    .expect("valid cube half extents"),
            ),
            completed_steps: 0,
        }
    }
}

impl Experiment {
    pub(super) fn position_metres(&self, body: Body) -> DVec3 {
        let state = match body {
            Body::Sphere => self.sphere,
            Body::Cube => self.cube,
        };
        state.motion().position_metres()
    }

    pub(super) fn is_running(&self) -> bool {
        self.completed_steps < PLAYBACK_STEPS
    }

    pub(super) fn advance(&mut self, elapsed_seconds: f64) -> Result<(), PairStepError> {
        let step = advance_pair(
            self.sphere,
            &self.sphere_collider,
            self.cube,
            &self.cube_collider,
            RESTITUTION,
            elapsed_seconds,
        )?;
        self.sphere = step.first;
        self.cube = step.second;
        self.completed_steps += 1;
        Ok(())
    }
}

fn body(position_metres: DVec3, velocity_metres_per_second: DVec3) -> RigidBodyState {
    let motion = LinearMotion::new(position_metres, velocity_metres_per_second)
        .expect("valid initial motion");
    RigidBodyState::new(BODY_MASS_KG, motion).expect("valid scenario mass")
}
