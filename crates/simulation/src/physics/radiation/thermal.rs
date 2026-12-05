use std::f64::consts::PI;

/// Stefan-Boltzmann cosntant in watts per square metre per kelvin to the fourth.
const STEFAN_BOLTZMANN: f64 = 5.670_374_419e-8;

/// Total radiated power across all wavelengths for spherical emitter.
///
/// The surface area is 4πr². By the Stefan-Boltzmann Law, each square
/// meter radiates σT⁴ watts at effecetive temperature T in kelvins.
pub(crate) fn spherical_luminosity_watts(radius_m: f64, effective_temperature_k: f64) -> f64 {
    let sphere_area_coefficient = 4.0 * PI;
    let radius_sqaured = radius_m.powi(2);
    let temperature_to_fourth = effective_temperature_k.powi(4);
    sphere_area_coefficient * STEFAN_BOLTZMANN * radius_sqaured * temperature_to_fourth
}
