use glam::DVec3;
use simulation::physics::gravity::{GravityError, acceleration_at};
use world::celestial::SphericalBody;

use super::fixtures::earth::{EARTH_MEAN_SURFACE_GRAVITY, EARTH_RADIUS_METRES, earth};

#[test]
fn matches_earths_published_mean_surface_gravity() {
    let point = DVec3::X * EARTH_RADIUS_METRES;
    let acceleration = acceleration_at(&earth(), DVec3::ZERO, point)
        .unwrap()
        .metres_per_second_squared();
    assert!(acceleration.abs_diff_eq(-DVec3::X * EARTH_MEAN_SURFACE_GRAVITY, 0.001));
}

#[test]
fn gravity_points_inward_on_opposite_sides() {
    let point = DVec3::Y * EARTH_RADIUS_METRES;
    let positive = acceleration_at(&earth(), DVec3::ZERO, point)
        .unwrap()
        .metres_per_second_squared();
    let negative = acceleration_at(&earth(), DVec3::ZERO, -point)
        .unwrap()
        .metres_per_second_squared();
    assert!(positive.y < 0.0);
    assert!(negative.y > 0.0);
    assert!(positive.abs_diff_eq(-negative, 1e-12));
}

#[test]
fn doubling_distance_from_the_centre_quarters_gravity() {
    let point = DVec3::Z * EARTH_RADIUS_METRES;
    let surface = acceleration_at(&earth(), DVec3::ZERO, point)
        .unwrap()
        .metres_per_second_squared();
    let at_two_radii = acceleration_at(&earth(), DVec3::ZERO, 2.0 * point)
        .unwrap()
        .metres_per_second_squared();
    assert!(surface.length() > 0.0);
    assert!(at_two_radii.abs_diff_eq(surface / 4.0, 1e-12));
}

#[test]
fn the_same_body_definition_can_be_used_at_two_centres() {
    let body = SphericalBody::new(5.0, 50.0).unwrap();
    let offset = DVec3::new(3.0, 4.0, 0.0);
    let expected = DVec3::new(-1.2, -1.6, 0.0);

    for centre in [DVec3::ZERO, DVec3::new(9.0, 20.0, -5.0)] {
        let acceleration = acceleration_at(&body, centre, centre + offset)
            .unwrap()
            .metres_per_second_squared();
        assert!(acceleration.abs_diff_eq(expected, 1e-12));
    }
}

#[test]
fn doubling_gm_doubles_gravity_at_the_same_position() {
    let body = SphericalBody::new(5.0, 50.0).unwrap();
    let stronger = SphericalBody::new(5.0, 100.0).unwrap();
    let point = DVec3::X * 5.0;
    let acceleration = acceleration_at(&body, DVec3::ZERO, point)
        .unwrap()
        .metres_per_second_squared();
    let stronger_acceleration = acceleration_at(&stronger, DVec3::ZERO, point)
        .unwrap()
        .metres_per_second_squared();

    assert!(acceleration.abs_diff_eq(-DVec3::X * 2.0, 1e-12));
    assert!(stronger_acceleration.abs_diff_eq(2.0 * acceleration, 1e-12));
}

#[test]
fn rejects_interior_queries() {
    let body = earth();
    for point in [DVec3::ZERO, DVec3::X * (EARTH_RADIUS_METRES - 1.0)] {
        assert_eq!(
            acceleration_at(&body, DVec3::ZERO, point),
            Err(GravityError::InsideBody)
        );
    }
}

#[test]
fn rejects_invalid_coordinates_and_unrepresentable_distances() {
    let body = earth();
    let invalid = DVec3::new(f64::NAN, 0.0, 0.0);
    assert_eq!(
        acceleration_at(&body, invalid, DVec3::ZERO),
        Err(GravityError::NonFiniteCoordinates)
    );
    assert_eq!(
        acceleration_at(&body, DVec3::ZERO, invalid),
        Err(GravityError::NonFiniteCoordinates)
    );
    assert_eq!(
        acceleration_at(&body, DVec3::ZERO, DVec3::splat(f64::MAX)),
        Err(GravityError::OutOfRange)
    );
}

#[test]
fn distance_calculation_handles_a_vector_whose_squared_length_overflows() {
    let body = SphericalBody::new(1.0, 4e280).unwrap();
    let acceleration = acceleration_at(&body, DVec3::ZERO, DVec3::X * 2e160)
        .unwrap()
        .metres_per_second_squared();
    assert!(acceleration.abs_diff_eq(-DVec3::X * 1e-40, 1e-54));
}
