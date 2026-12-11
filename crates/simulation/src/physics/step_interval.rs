use std::{error::Error, fmt, time::Duration};

/// A finite, non-negative interval. Floating-point seconds retain subnanosecond
/// impact timing that cannot be represented by `Duration`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StepInterval(f64);

impl StepInterval {
    pub fn from_seconds(seconds: f64) -> Result<Self, InvalidStepInterval> {
        if !seconds.is_finite() || seconds < 0.0 {
            return Err(InvalidStepInterval);
        }
        Ok(Self(seconds))
    }

    pub const fn as_seconds(self) -> f64 {
        self.0
    }

    pub(super) fn split_at_fraction(self, fraction: StepFraction) -> (Self, Self) {
        let before = self.0 * fraction.value();
        (Self(before), Self(self.0 - before))
    }
}

impl From<Duration> for StepInterval {
    fn from(duration: Duration) -> Self {
        Self(duration.as_secs_f64())
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct InvalidStepInterval;

impl fmt::Display for InvalidStepInterval {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("elapsed seconds must be finite and non-negative")
    }
}

impl Error for InvalidStepInterval {}

/// A dimensionless location in an interval, inclusive of both endpoints.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct StepFraction(f64);

impl StepFraction {
    pub(super) fn new(fraction: f64) -> Option<Self> {
        (0.0..=1.0).contains(&fraction).then_some(Self(fraction))
    }

    pub(super) const fn value(self) -> f64 {
        self.0
    }
}
