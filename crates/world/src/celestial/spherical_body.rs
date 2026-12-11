use std::{error::Error, fmt};

/// Properties of a spherically symmetric source for Newtonian gravity.
#[derive(Clone, Copy, Debug)]
pub struct SphericalBody {
    radius_metres: f64,
    gravitational_parameter: f64,
}

impl SphericalBody {
    /// Creates a body from its radius (m) and standard gravitational parameter GM (m³/s²).
    pub const fn new(
        radius_metres: f64,
        gravitational_parameter: f64,
    ) -> Result<Self, SphericalBodyError> {
        if !radius_metres.is_finite() || radius_metres <= 0.0 {
            return Err(SphericalBodyError::InvalidRadius);
        }
        if !gravitational_parameter.is_finite() || gravitational_parameter <= 0.0 {
            return Err(SphericalBodyError::InvalidGravitationalParameter);
        }

        Ok(Self {
            radius_metres,
            gravitational_parameter,
        })
    }

    pub const fn radius_metres(&self) -> f64 {
        self.radius_metres
    }

    /// Standard gravitational parameter GM in m³/s².
    pub const fn gravitational_parameter(&self) -> f64 {
        self.gravitational_parameter
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SphericalBodyError {
    InvalidRadius,
    InvalidGravitationalParameter,
}

impl fmt::Display for SphericalBodyError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::InvalidRadius => "radius must be positive and finite",
            Self::InvalidGravitationalParameter => "GM must be positive and finite",
        })
    }
}

impl Error for SphericalBodyError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_invalid_radius() {
        for radius in [0.0, -1.0, f64::INFINITY, f64::NAN] {
            assert_eq!(
                SphericalBody::new(radius, 50.0).unwrap_err(),
                SphericalBodyError::InvalidRadius
            )
        }
    }

    #[test]
    fn rejects_invalid_gravitational_parameter() {
        for gm in [0.0, -1.0, f64::INFINITY, f64::NAN] {
            assert_eq!(
                SphericalBody::new(5.0, gm).unwrap_err(),
                SphericalBodyError::InvalidGravitationalParameter
            );
        }
    }
}
