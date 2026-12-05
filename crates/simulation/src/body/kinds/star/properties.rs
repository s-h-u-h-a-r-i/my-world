/// The physical properties needed to calculate a star's thermal luminosity.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StellarProperties {
    pub radius_m: f64,
    pub effective_temperature_k: f64,
}

impl StellarProperties {
    pub(super) const fn is_valid(self) -> bool {
        self.radius_m.is_finite()
            && self.radius_m > 0.0
            && self.effective_temperature_k.is_finite()
            && self.effective_temperature_k > 0.0
    }
}
