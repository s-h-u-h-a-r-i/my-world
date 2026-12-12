use std::{f64::consts::PI, time::Duration};

use bevy::math::DVec3;
use simulation::physics::{
    Acceleration, Orientation, StepInterval,
    rigid_bodies::{AngularMotion, LinearMotion, PointImpulse, PrincipalInertia},
};

use super::super::{initial_conditions::authored_body, playback::Playback};

pub(super) const STEP_INTERVAL: Duration = Duration::from_millis(20);
pub(super) const CUBE_EDGE_METRES: f64 = 2.0;

const CUBE_MASS_KG: f64 = 3.0;
const UNIFORM_CUBE_INERTIA_FACTOR: f64 = 1.0 / 6.0;
const IMPULSE_NEWTON_SECONDS: DVec3 = DVec3::new(PI, 0.0, 0.0);
const PLAYBACK_STEPS: usize = 100;

#[derive(Clone)]
pub(super) struct Experiment {
    linear: LinearMotion,
    angular: AngularMotion,
}

pub(super) fn playback() -> Playback<Experiment> {
    Playback::new(Experiment::initial(), PLAYBACK_STEPS, Experiment::advance)
}

impl Experiment {
    fn initial() -> Self {
        let moment = UNIFORM_CUBE_INERTIA_FACTOR * CUBE_MASS_KG * CUBE_EDGE_METRES.powi(2);
        let inertia = PrincipalInertia::new(DVec3::splat(moment)).expect("valid cube inertia");
        let angular = AngularMotion::new(inertia, Orientation::IDENTITY, DVec3::ZERO)
            .expect("valid initial angular state");
        let body =
            authored_body(CUBE_MASS_KG, DVec3::ZERO, DVec3::ZERO).with_angular_motion(angular);
        let top_face_centre_meters = DVec3::Y * (CUBE_EDGE_METRES * 0.5);
        let launched = PointImpulse::new(top_face_centre_meters, IMPULSE_NEWTON_SECONDS)
            .expect("valid authored impulse")
            .apply_to(body)
            .expect("impulse must keep cube motion representable");

        Self {
            linear: launched.linear_body().motion(),
            angular: launched.angular_motion(),
        }
    }

    pub(super) fn position_metres(&self) -> DVec3 {
        self.linear.position_metres()
    }

    pub(super) fn orientation(&self) -> Orientation {
        self.angular.orientation()
    }

    fn advance(&mut self, elapsed: StepInterval) {
        let linear = self
            .linear
            .advance_with_constant_acceleration(Acceleration::ZERO, elapsed)
            .expect("authored cube translation must remain representable");
        let angular = self
            .angular
            .advance_torque_free(elapsed)
            .expect("authored cube rotation must remain representable");

        self.linear = linear;
        self.angular = angular;
    }
}
