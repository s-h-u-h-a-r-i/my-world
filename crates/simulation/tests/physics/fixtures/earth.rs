use world::celestial::SphericalBody;

pub const EARTH_RADIUS_METRES: f64 = 6_371_000.0;
const EARTH_GM: f64 = 3.986_004_355_07e14;
pub const EARTH_MEAN_SURFACE_GRAVITY: f64 = 9.820;

pub fn earth() -> SphericalBody {
    SphericalBody::new(EARTH_RADIUS_METRES, EARTH_GM).unwrap()
}
