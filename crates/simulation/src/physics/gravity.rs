use crate::Vector3;

#[derive(Clone, Copy, Debug)]
pub struct Gravity {
    constant: f64,
}

pub(crate) enum GravityError {
    CoincidentPositions,
    UnrepresentableForce,
}

impl Gravity {
    pub const NEWTONIAN: Self = Self {
        constant: 6.67430e-11,
    };

    pub(crate) fn force_on(
        self,
        receiver_mass_kg: f64,
        source_mass_kg: f64,
        displacement_m: Vector3,
    ) -> Result<Vector3, GravityError> {
        let distance_m = displacement_m.length();
        if distance_m == 0.0 {
            return Err(GravityError::CoincidentPositions);
        }
        if !distance_m.is_finite() {
            return Err(GravityError::UnrepresentableForce);
        }

        let magnitude_n =
            ((self.constant * receiver_mass_kg) / distance_m) * (source_mass_kg / distance_m);
        let force_n = displacement_m.divide_by(distance_m).scaled(magnitude_n);
        if !force_n.is_finite() {
            return Err(GravityError::UnrepresentableForce);
        }
        Ok(force_n)
    }
}
