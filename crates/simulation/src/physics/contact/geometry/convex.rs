use std::{error::Error, fmt};

use glam::DVec3;
use parry3d_f64::shape::{Ball, Cuboid, Shape};

/// A convex shape in collider-local coordinates, with dimensions in metres.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ConvexGeometry(ShapeDimensions);

#[derive(Clone, Copy, Debug, PartialEq)]
enum ShapeDimensions {
    Sphere { radius_metres: f64 },
    Cuboid { half_extents_metres: DVec3 },
}

impl ConvexGeometry {
    pub fn sphere(radius_metres: f64) -> Result<Self, InvalidGeometry> {
        if !radius_metres.is_finite() || radius_metres <= 0.0 {
            return Err(InvalidGeometry);
        }
        Ok(Self(ShapeDimensions::Sphere { radius_metres }))
    }

    pub fn cuboid(half_extents_metres: DVec3) -> Result<Self, InvalidGeometry> {
        if !half_extents_metres.is_finite() || half_extents_metres.min_element() <= 0.0 {
            return Err(InvalidGeometry);
        }
        Ok(Self(ShapeDimensions::Cuboid {
            half_extents_metres,
        }))
    }

    pub(in crate::physics::contact) fn scale_metres(self) -> f64 {
        match self.0 {
            ShapeDimensions::Sphere { radius_metres } => radius_metres,
            ShapeDimensions::Cuboid {
                half_extents_metres,
            } => half_extents_metres.max_element(),
        }
    }

    pub(in crate::physics::contact) fn with_scaled_shape<T>(
        self,
        scale_metres: f64,
        query: impl FnOnce(&dyn Shape) -> T,
    ) -> Option<T> {
        match self.0 {
            ShapeDimensions::Sphere { radius_metres } => {
                let radius = radius_metres / scale_metres;
                (radius > 0.0).then(|| query(&Ball::new(radius)))
            }
            ShapeDimensions::Cuboid {
                half_extents_metres,
            } => {
                let half_extents = half_extents_metres / scale_metres;
                (half_extents.min_element() > 0.0).then(|| query(&Cuboid::new(half_extents)))
            }
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct InvalidGeometry;

impl fmt::Display for InvalidGeometry {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("collider dimensions must be positive and finite")
    }
}

impl Error for InvalidGeometry {}
