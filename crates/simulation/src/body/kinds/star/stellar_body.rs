use super::{StellarProperties, StellarType};
use crate::{BodyId, physics::radiation::spherical_luminosity_watts};

#[derive(Debug)]
pub struct Star {
    id: BodyId,
    stellar_type: StellarType,
    properties: StellarProperties,
}

impl Star {
    pub fn new(
        id: BodyId,
        stellar_type: StellarType,
        properties: StellarProperties,
    ) -> Option<Star> {
        if !properties.is_valid() {
            return None;
        }

        let star = Self {
            id,
            stellar_type,
            properties,
        };
        let luminosity = star.luminosity_watts();
        (luminosity.is_finite() && luminosity > 0.0).then_some(star)
    }

    pub fn body_id(&self) -> BodyId {
        self.id
    }

    pub fn stellar_type(&self) -> StellarType {
        self.stellar_type
    }

    pub fn properties(&self) -> StellarProperties {
        self.properties
    }

    pub fn luminosity_watts(&self) -> f64 {
        spherical_luminosity_watts(
            self.properties.radius_m,
            self.properties.effective_temperature_k,
        )
    }
}
