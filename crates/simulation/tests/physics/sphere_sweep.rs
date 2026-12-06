use glam::DVec3;
use simulation::physics::contact::{SphereSweep, SphereSweepError, first_sphere_contact};

fn sweep(radius: f64, start: DVec3, end: DVec3) -> SphereSweep {
    SphereSweep::new(radius, start, end).unwrap()
}

#[test]
fn detects_first_contact_even_when_both_endpoints_are_clear() {
    let first = sweep(1.0, DVec3::X * 5.0, -DVec3::X * 5.0);
    let second = sweep(2.0, DVec3::ZERO, DVec3::ZERO);
    let contact = first_sphere_contact(&first, &second).unwrap().unwrap();

    assert!((contact.fraction - 0.2).abs() < 1e-12);
    assert!(contact.normal_toward_first.abs_diff_eq(DVec3::X, 1e-12));
}

#[test]
fn detects_contact_when_both_spheres_move() {
    let first = sweep(1.0, -DVec3::X * 4.0, DVec3::ZERO);
    let second = sweep(1.0, DVec3::X * 4.0, DVec3::ZERO);
    let contact = first_sphere_contact(&first, &second).unwrap().unwrap();

    assert!((contact.fraction - 0.75).abs() < 1e-12);
    assert!(contact.normal_toward_first.abs_diff_eq(-DVec3::X, 1e-12));
}

#[test]
fn detects_grazing_contact() {
    let first = sweep(1.0, DVec3::new(-4.0, 2.0, 0.0), DVec3::new(4.0, 2.0, 0.0));
    let second = sweep(1.0, DVec3::ZERO, DVec3::ZERO);
    let contact = first_sphere_contact(&first, &second).unwrap().unwrap();

    assert!((contact.fraction - 0.5).abs() < 1e-12);
    assert!(contact.normal_toward_first.abs_diff_eq(DVec3::Y, 1e-12));
}

#[test]
fn detects_contact_at_the_end_of_the_step() {
    let first = sweep(1.0, DVec3::X * 4.0, DVec3::X * 2.0);
    let second = sweep(1.0, DVec3::ZERO, DVec3::ZERO);
    let contact = first_sphere_contact(&first, &second).unwrap().unwrap();

    assert_eq!(contact.fraction, 1.0);
    assert_eq!(contact.normal_toward_first, DVec3::X);
}

#[test]
fn ignores_misses_and_hits_beyond_the_step() {
    let second = sweep(1.0, DVec3::ZERO, DVec3::ZERO);
    let miss = sweep(1.0, DVec3::new(-4.0, 3.0, 0.0), DVec3::new(4.0, 3.0, 0.0));
    let late = sweep(1.0, DVec3::X * 4.0, DVec3::X * 3.0);
    let still = sweep(1.0, DVec3::X * 4.0, DVec3::X * 4.0);

    for first in [miss, late, still] {
        assert_eq!(first_sphere_contact(&first, &second), Ok(None));
    }
}

#[test]
fn distinguishes_existing_touch_from_initial_overlap() {
    let second = sweep(1.0, DVec3::ZERO, DVec3::ZERO);
    let touching = sweep(1.0, DVec3::X * 2.0, DVec3::X * 3.0);
    let overlapping = sweep(1.0, DVec3::X, DVec3::X * 3.0);
    let contact = first_sphere_contact(&touching, &second).unwrap().unwrap();

    assert_eq!(contact.fraction, 0.0);
    assert_eq!(contact.normal_toward_first, DVec3::X);
    assert_eq!(
        first_sphere_contact(&overlapping, &second),
        Err(SphereSweepError::InitiallyOverlapping)
    );
}

#[test]
fn rejects_invalid_geometry() {
    assert_eq!(
        SphereSweep::new(0.0, DVec3::ZERO, DVec3::ZERO),
        Err(SphereSweepError::InvalidRadius)
    );
    assert_eq!(
        SphereSweep::new(1.0, DVec3::ZERO, DVec3::splat(f64::NAN)),
        Err(SphereSweepError::NonFiniteCentre)
    );
}

#[test]
fn detects_an_oblique_touch_at_the_step_boundary() {
    let first = sweep(1.0, DVec3::new(4.0, 4.0, 0.0), DVec3::new(3.0, 4.0, 0.0));
    let second = sweep(4.0, DVec3::ZERO, DVec3::ZERO);
    let contact = first_sphere_contact(&first, &second).unwrap().unwrap();

    assert!((contact.fraction - 1.0).abs() < 1e-12);
    assert!(
        contact
            .normal_toward_first
            .abs_diff_eq(DVec3::new(0.6, 0.8, 0.0), 1e-12)
    );
}
