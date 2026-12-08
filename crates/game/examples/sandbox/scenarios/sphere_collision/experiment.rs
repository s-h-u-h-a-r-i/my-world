use std::time::Duration;

use bevy::{math::DVec3, prelude::Resource};
use simulation::physics::{
    contact::{PairStepError, Restitution, advance_sphere_pair},
    rigid_bodies::{LinearMotion, RigidBodyState},
};

pub(super) const SPHERE_RADIUS_METRES: f64 = 1.0;
pub(super) const STEP_INTERVAL: Duration = Duration::from_millis(10);

const SPHERE_MASS_KG: f64 = 2.0;
const INITIAL_OFFSET_METRES: f64 = 3.0;
const APPROACH_SPEED_METRES_PER_SECOND: f64 = 2.0;
const PLAYBACK_STEPS: usize = 150;
const RESTITUTION: Restitution = Restitution::PERFECTLY_ELASTIC;

/// State of the force-free, head-on collision experiment.
#[derive(Resource)]
pub(super) struct CollisionExperiment {
    bodies: [RigidBodyState; 2],
    completed_steps: usize,
}

impl Default for CollisionExperiment {
    fn default() -> Self {
        let offset = DVec3::X * INITIAL_OFFSET_METRES;
        let velocity = DVec3::X * APPROACH_SPEED_METRES_PER_SECOND;
        Self {
            bodies: [
                sphere_body(-offset, velocity),
                sphere_body(offset, -velocity),
            ],
            completed_steps: 0,
        }
    }
}

impl CollisionExperiment {
    pub(super) fn bodies(&self) -> &[RigidBodyState; 2] {
        &self.bodies
    }

    pub(super) fn is_complete(&self) -> bool {
        self.completed_steps >= PLAYBACK_STEPS
    }

    pub(super) fn advance(&self, elapsed_seconds: f64) -> Result<Option<Self>, PairStepError> {
        if self.is_complete() {
            return Ok(None);
        }

        let [first, second] = self.bodies;
        let result = advance_sphere_pair(
            first,
            SPHERE_RADIUS_METRES,
            second,
            SPHERE_RADIUS_METRES,
            RESTITUTION,
            elapsed_seconds,
        )?;
        Ok(Some(Self {
            bodies: [result.first, result.second],
            completed_steps: self.completed_steps + 1,
        }))
    }
}

fn sphere_body(position_metres: DVec3, velocity_metres_per_second: DVec3) -> RigidBodyState {
    let motion = LinearMotion::new(position_metres, velocity_metres_per_second)
        .expect("valid initial motion");
    RigidBodyState::new(SPHERE_MASS_KG, motion).expect("valid sphere mass")
}
