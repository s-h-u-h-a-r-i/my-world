//! NASA's Earth Fact Sheet supplies the mean radius and gravity. JPL DE440 supplies GM.
//! <https://nssdc.gsfc.nasa.gov/planetary/factsheet/earthfact.html>
//! <https://ssd.jpl.nasa.gov/astro_par.html>

use world::celestial::SphericalBody;

pub const EARTH_RADIUS_METRES: f64 = 6_371_000.0;
const EARTH_GM: f64 = 3.986_004_355_07e14;
/// Published mean surface gravity in m/s².
pub const EARTH_MEAN_SURFACE_GRAVITY: f64 = 9.820;

pub fn earth() -> SphericalBody {
    SphericalBody::new(EARTH_RADIUS_METRES, EARTH_GM).unwrap()
}
