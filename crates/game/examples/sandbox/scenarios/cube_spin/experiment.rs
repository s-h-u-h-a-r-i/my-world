use std::f64::consts::PI;

use bevy::math::DVec3;
use bevy::prelude::{ContextExt, Result};
use simulation::physics::{
    Acceleration, Orientation, StepInterval,
    rigid_bodies::{AngularMotion, LinearMotion, PointImpulse, PrincipalInertia},
};

use super::super::initial_conditions::authored_body;

pub(super) const CUBE_EDGE_METRES: f64 = 2.0;

const CUBE_MASS_KG: f64 = 3.0;
// A uniform solid cube has the same central moment (kg·m²) about each principal axis.
// Equal edges reduce the rectangular prism's m(a² + b²)/12 to m a²/6.
// https://courses.grainger.illinois.edu/tam212/su2025/rem.html#rem-er
const UNIFORM_CUBE_INERTIA_FACTOR: f64 = 1.0 / 6.0;
const IMPULSE_NEWTON_SECONDS: DVec3 = DVec3::new(PI, 0.0, 0.0);

#[derive(Clone)]
pub(super) struct Experiment {
    linear: LinearMotion,
    angular: AngularMotion,
}

impl Experiment {
    pub(super) fn initial() -> Result<Self> {
        let moment = UNIFORM_CUBE_INERTIA_FACTOR * CUBE_MASS_KG * CUBE_EDGE_METRES.powi(2);
        let inertia =
            PrincipalInertia::new(DVec3::splat(moment)).context("could not set cube inertia")?;
        let angular = AngularMotion::new(inertia, Orientation::IDENTITY, DVec3::ZERO)
            .context("could not set initial cube rotation")?;
        let body =
            authored_body(CUBE_MASS_KG, DVec3::ZERO, DVec3::ZERO)?.with_angular_motion(angular);
        let top_face_centre_metres = DVec3::Y * (CUBE_EDGE_METRES * 0.5);
        let launched = PointImpulse::new(top_face_centre_metres, IMPULSE_NEWTON_SECONDS)
            .context("could not construct the cube's starting impulse")?
            .apply_to(body)
            .context("could not apply the cube's starting impulse")?;

        Ok(Self {
            linear: launched.linear_body().motion(),
            angular: launched.angular_motion(),
        })
    }

    pub(super) fn position_metres(&self) -> DVec3 {
        self.linear.position_metres()
    }

    pub(super) fn orientation(&self) -> Orientation {
        self.angular.orientation()
    }

    pub(super) fn advance(&self, elapsed: StepInterval) -> Result<Self> {
        let linear = self
            .linear
            .advance_with_constant_acceleration(Acceleration::ZERO, elapsed)
            .context("could not advance cube translation")?;
        let angular = self
            .angular
            .advance_torque_free(elapsed)
            .context("could not advance cube rotation")?;

        Ok(Self { linear, angular })
    }
}
