use std::fmt;

use crate::physics::mechanics::GravityError;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SimulationError {
    InvalidBody { index: usize },
    InvalidTimeStep,
    CoincidentBodies,
    NumericalOverflow,
}

impl From<GravityError> for SimulationError {
    fn from(error: GravityError) -> Self {
        match error {
            GravityError::CoincidentPositions => Self::CoincidentBodies,
            GravityError::UnrepresentableForce => Self::NumericalOverflow,
        }
    }
}

impl fmt::Display for SimulationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SimulationError::InvalidBody { index } => {
                write!(f, "invalid body at batch index {index}")
            }
            SimulationError::InvalidTimeStep => {
                f.write_str("the time step must be finite and positive")
            }
            SimulationError::CoincidentBodies => {
                f.write_str("point masses occupy the same position")
            }
            SimulationError::NumericalOverflow => {
                f.write_str("the calculated state cannot be represented")
            }
        }
    }
}

impl std::error::Error for SimulationError {}
