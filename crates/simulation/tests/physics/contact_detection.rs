use std::f64::consts::FRAC_PI_4;

use glam::{DQuat, DVec3};
use simulation::physics::{
    Orientation,
    contact::{
        Collider, ColliderSweep, ConvexGeometry, InvalidGeometry, SweepError, first_contact,
    },
};

use super::fixtures::sphere;

fn sweep(collider: &Collider, start: DVec3, end: DVec3) -> ColliderSweep<'_> {
    ColliderSweep::new(collider, start, end).unwrap()
}

#[test]
fn detects_first_contact_even_when_both_endpoints_are_clear() {
    let first_collider = sphere(1.0);
    let first = sweep(&first_collider, DVec3::X * 5.0, -DVec3::X * 5.0);
    let second_collider = sphere(2.0);
    let second = sweep(&second_collider, DVec3::ZERO, DVec3::ZERO);
    let contact = first_contact(&first, &second).unwrap().unwrap();

    assert!((contact.fraction() - 0.2).abs() < 1e-12);
    assert!(contact.normal().toward_first().abs_diff_eq(DVec3::X, 1e-12));
}

#[test]
fn detects_contact_when_both_spheres_move() {
    let first_collider = sphere(1.0);
    let first = sweep(&first_collider, -DVec3::X * 4.0, DVec3::ZERO);
    let second_collider = sphere(1.0);
    let second = sweep(&second_collider, DVec3::X * 4.0, DVec3::ZERO);
    let contact = first_contact(&first, &second).unwrap().unwrap();

    assert!((contact.fraction() - 0.75).abs() < 1e-12);
    assert!(
        contact
            .normal()
            .toward_first()
            .abs_diff_eq(-DVec3::X, 1e-12)
    );
}

#[test]
fn detects_grazing_contact() {
    let first_collider = sphere(1.0);
    let first = sweep(
        &first_collider,
        DVec3::new(-4.0, 2.0, 0.0),
        DVec3::new(4.0, 2.0, 0.0),
    );
    let second_collider = sphere(1.0);
    let second = sweep(&second_collider, DVec3::ZERO, DVec3::ZERO);
    let contact = first_contact(&first, &second).unwrap().unwrap();

    assert!((contact.fraction() - 0.5).abs() < 1e-12);
    assert!(contact.normal().toward_first().abs_diff_eq(DVec3::Y, 1e-12));
}

#[test]
fn detects_contact_at_the_end_of_the_step() {
    let first_collider = sphere(1.0);
    let first = sweep(&first_collider, DVec3::X * 4.0, DVec3::X * 2.0);
    let second_collider = sphere(1.0);
    let second = sweep(&second_collider, DVec3::ZERO, DVec3::ZERO);
    let contact = first_contact(&first, &second).unwrap().unwrap();

    assert_eq!(contact.fraction(), 1.0);
    assert_eq!(contact.normal().toward_first(), DVec3::X);
}

#[test]
fn endpoint_fallback_uses_supplied_position_after_a_long_sweep() {
    let sphere = Collider::new(ConvexGeometry::sphere(1.0).unwrap());
    let first = sweep(
        &sphere,
        DVec3::new(-32_770.0, 1.6, 0.0),
        DVec3::new(-1.2, 1.6, 0.0),
    );
    let second = sweep(&sphere, DVec3::ZERO, DVec3::ZERO);

    // The endpoint is a 3-4-5 triangle scaled to the two radii (2 m).
    let contact = first_contact(&first, &second).unwrap().unwrap();
    assert_eq!(contact.fraction(), 1.0);
    assert!(
        contact
            .normal()
            .toward_first()
            .abs_diff_eq(DVec3::new(-0.6, 0.8, 0.0), 1e-12,)
    );
}

#[test]
fn ignores_misses_and_hits_beyond_the_step() {
    let collider = sphere(1.0);
    let second = sweep(&collider, DVec3::ZERO, DVec3::ZERO);
    let miss = sweep(
        &collider,
        DVec3::new(-4.0, 3.0, 0.0),
        DVec3::new(4.0, 3.0, 0.0),
    );
    let late = sweep(&collider, DVec3::X * 4.0, DVec3::X * 3.0);
    let still = sweep(&collider, DVec3::X * 4.0, DVec3::X * 4.0);

    for first in [miss, late, still] {
        assert_eq!(first_contact(&first, &second), Ok(None));
    }
}

#[test]
fn distinguishes_existing_touch_from_initial_overlap() {
    let collider = sphere(1.0);
    let second = sweep(&collider, DVec3::ZERO, DVec3::ZERO);
    let touching = sweep(&collider, DVec3::X * 2.0, DVec3::X * 3.0);
    let overlapping = sweep(&collider, DVec3::X, DVec3::X * 3.0);
    let contact = first_contact(&touching, &second).unwrap().unwrap();

    assert_eq!(contact.fraction(), 0.0);
    assert_eq!(contact.normal().toward_first(), DVec3::X);
    assert_eq!(
        first_contact(&overlapping, &second),
        Err(SweepError::InitiallyOverlapping)
    );
}

#[test]
fn rejects_invalid_geometry() {
    assert_eq!(ConvexGeometry::sphere(0.0), Err(InvalidGeometry));
    assert_eq!(ConvexGeometry::cuboid(DVec3::X), Err(InvalidGeometry));
    assert_eq!(
        ColliderSweep::new(&sphere(1.0), DVec3::ZERO, DVec3::splat(f64::NAN)),
        Err(SweepError::NonFinitePosition)
    );
}

#[test]
fn detects_an_oblique_touch_at_the_step_boundary() {
    let first_collider = sphere(1.0);
    let first = sweep(
        &first_collider,
        DVec3::new(4.0, 4.0, 0.0),
        DVec3::new(3.0, 4.0, 0.0),
    );
    let second_collider = sphere(4.0);
    let second = sweep(&second_collider, DVec3::ZERO, DVec3::ZERO);
    let contact = first_contact(&first, &second).unwrap().unwrap();

    assert!((contact.fraction() - 1.0).abs() < 1e-12);
    assert!(
        contact
            .normal()
            .toward_first()
            .abs_diff_eq(DVec3::new(0.6, 0.8, 0.0), 1e-12)
    );
}

#[test]
fn uses_the_fixed_collider_pose_and_reports_the_normal_in_world_space() {
    let orientation = DQuat::from_rotation_z(FRAC_PI_4);
    let face_normal = orientation * DVec3::X;
    let sphere = sphere(1.0);
    let cuboid = Collider::new(ConvexGeometry::cuboid(DVec3::new(2.0, 1.0, 1.0)).unwrap())
        .with_local_pose(face_normal * 2.0, Orientation::new(orientation).unwrap())
        .unwrap();
    let moving = sweep(&sphere, face_normal * 7.0, face_normal);
    let stationary = sweep(&cuboid, DVec3::ZERO, DVec3::ZERO);

    // Along the face normal, the contact coordinate is the 2 m offset plus
    // the 2 m half extent and 1 m sphere radius, leaving 2 m of a 6 m sweep.
    let expected_fraction = 1.0 / 3.0;
    let tolerance = 1e-6;
    let hit = first_contact(&moving, &stationary).unwrap().unwrap();
    let reversed = first_contact(&stationary, &moving).unwrap().unwrap();
    assert!(
        (hit.fraction() - expected_fraction).abs() < tolerance,
        "{hit:?}"
    );
    assert!(
        (reversed.fraction() - expected_fraction).abs() < tolerance,
        "{reversed:?}"
    );
    assert!(
        hit.normal()
            .toward_first()
            .abs_diff_eq(face_normal, tolerance),
        "{hit:?}"
    );
    assert!(
        reversed
            .normal()
            .toward_first()
            .abs_diff_eq(-face_normal, tolerance),
        "{reversed:?}"
    );
}
