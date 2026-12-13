use crate::physics::{StepInterval, contact::ContactNormal, step_interval::StepFraction};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SweepContact {
    fraction: StepFraction,
    normal: ContactNormal,
}

impl SweepContact {
    pub(super) const fn new(fraction: StepFraction, normal: ContactNormal) -> Self {
        Self { fraction, normal }
    }

    /// Fraction of the translation interval elapsed at first contact.
    pub const fn fraction(self) -> f64 {
        self.fraction.value()
    }

    /// World-space unit normal pointing toward the first collider.
    pub const fn normal(self) -> ContactNormal {
        self.normal
    }

    pub(in crate::physics::contact) fn split_interval(
        self,
        elapsed: StepInterval,
    ) -> (StepInterval, StepInterval) {
        elapsed.split_at_fraction(self.fraction)
    }
}
