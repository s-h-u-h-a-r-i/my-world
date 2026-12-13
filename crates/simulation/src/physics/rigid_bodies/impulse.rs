use std::{error::Error, fmt};

use glam::DVec3;

use super::{AngularMotionError, LinearMotion, MotionError, RotatingBodyState};

/// An impulse (N·s) applied at a point (m), both in world coordinates.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PointImpulse {
    point_metres: DVec3,
    impulse_newton_seconds: DVec3,
}

impl PointImpulse {
    pub fn new(
        point_metres: DVec3,
        impulse_newton_seconds: DVec3,
    ) -> Result<Self, InvalidPointImpulse> {
        if !point_metres.is_finite() || !impulse_newton_seconds.is_finite() {
            return Err(InvalidPointImpulse);
        }
        Ok(Self {
            point_metres,
            impulse_newton_seconds,
        })
    }

    /// Applies an instantaneous impulse to a free rigid body without changing its pose.
    /// The momentum changes are J and r × J, where r is measured from the centre of mass.
    /// See [Stanford's impulse derivation](https://web.stanford.edu/class/cs205b/lectures/lecture8.pdf#page=8).
    ///
    /// A translation-only body cannot receive a point impulse:
    /// ```compile_fail,E0308
    /// use simulation::physics::rigid_bodies::{PointImpulse, RigidBodyState};
    ///
    /// fn apply_to_translation_only(impulse: PointImpulse, body: RigidBodyState) {
    ///     let _ = impulse.apply_to(body);
    /// }
    /// ```
    pub fn apply_to(self, body: RotatingBodyState) -> Result<RotatingBodyState, ImpulseOutOfRange> {
        let impulse = self.impulse_newton_seconds;
        if impulse == DVec3::ZERO {
            return Ok(body);
        }

        let linear_body = body.linear_body();
        let motion = linear_body.motion();
        let centre_metres = motion.position_metres();
        let velocity = motion.velocity_metres_per_second() + impulse / linear_body.mass_kg();
        let next_motion =
            LinearMotion::new(centre_metres, velocity).map_err(ImpulseOutOfRange::LinearMotion)?;

        let angular = body.angular_motion();
        let offset_metres = self.point_metres - centre_metres;
        let angular_momentum =
            angular.angular_momentum_kg_metres_squared_per_second() + offset_metres.cross(impulse);
        let next_angular = angular
            .with_angular_momentum(angular_momentum)
            .map_err(ImpulseOutOfRange::AngularMotion)?;

        Ok(linear_body
            .with_motion(next_motion)
            .with_angular_motion(next_angular))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct InvalidPointImpulse;

impl fmt::Display for InvalidPointImpulse {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("impulse and application point must be finite")
    }
}

impl Error for InvalidPointImpulse {}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ImpulseOutOfRange {
    LinearMotion(MotionError),
    AngularMotion(AngularMotionError),
}

impl fmt::Display for ImpulseOutOfRange {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::LinearMotion(error) => write!(
                formatter,
                "could not apply impulse to linear motion: {error}"
            ),
            Self::AngularMotion(error) => write!(
                formatter,
                "could not apply impulse to angular motion: {error}"
            ),
        }
    }
}

impl Error for ImpulseOutOfRange {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        Some(match self {
            Self::LinearMotion(error) => error,
            Self::AngularMotion(error) => error,
        })
    }
}
