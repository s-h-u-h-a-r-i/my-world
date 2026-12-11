use glam::DVec3;
use simulation::physics::{
    Acceleration, InvalidAcceleration, InvalidStepInterval, StepInterval,
    gravity::acceleration_at,
    rigid_bodies::{LinearMotion, MotionError},
};

use super::fixtures::earth::{EARTH_MEAN_SURFACE_GRAVITY, EARTH_RADIUS_METRES, earth};

#[test]
fn a_body_released_from_rest_falls_under_gravity() {
    let earth = earth();
    let start = DVec3::X * (EARTH_RADIUS_METRES + 10.0);
    let mut motion = LinearMotion::new(start, DVec3::ZERO).unwrap();

    // Sample the spherical field anew each step.
    let step = StepInterval::from_seconds(0.01).unwrap();
    let steps_in_one_second = 100;
    for _ in 0..steps_in_one_second {
        let acceleration = acceleration_at(&earth, DVec3::ZERO, motion.position_metres()).unwrap();
        motion = motion
            .advance_with_constant_acceleration(acceleration, step)
            .unwrap();
    }

    let expected_displacement = -DVec3::X * (0.5 * EARTH_MEAN_SURFACE_GRAVITY);
    let expected_velocity = -DVec3::X * EARTH_MEAN_SURFACE_GRAVITY;
    assert!((motion.position_metres() - start).abs_diff_eq(expected_displacement, 0.001));
    assert!(
        motion
            .velocity_metres_per_second()
            .abs_diff_eq(expected_velocity, 0.001)
    );
}

#[test]
fn zero_acceleration_preserves_velocity() {
    let initial_velocity = DVec3::new(2.0, -3.0, 0.5);
    let initial_position = DVec3::new(1.0, 2.0, 3.0);
    let initial = LinearMotion::new(initial_position, initial_velocity).unwrap();
    let result = initial
        .advance_with_constant_acceleration(
            Acceleration::ZERO,
            StepInterval::from_seconds(2.0).unwrap(),
        )
        .unwrap();

    assert_eq!(result.position_metres(), DVec3::new(5.0, -4.0, 4.0));
    assert_eq!(result.velocity_metres_per_second(), initial_velocity);
}

#[test]
fn rejects_invalid_and_unrepresentable_motion() {
    let invalid = DVec3::new(f64::NAN, 0.0, 0.0);
    assert_eq!(
        LinearMotion::new(invalid, DVec3::ZERO),
        Err(MotionError::NonFiniteInput)
    );
    assert_eq!(
        LinearMotion::new(DVec3::ZERO, invalid),
        Err(MotionError::NonFiniteInput)
    );

    assert_eq!(Acceleration::new(invalid), Err(InvalidAcceleration));
    let initial = LinearMotion::new(DVec3::ZERO, DVec3::ZERO).unwrap();
    assert_eq!(
        initial.advance_with_constant_acceleration(
            Acceleration::new(DVec3::X * f64::MAX).unwrap(),
            StepInterval::from_seconds(2.0).unwrap(),
        ),
        Err(MotionError::OutOfRange)
    );
}

#[test]
fn rejects_negative_and_non_finite_elapsed_time() {
    for seconds in [-0.01, f64::NAN, f64::INFINITY] {
        assert_eq!(
            StepInterval::from_seconds(seconds),
            Err(InvalidStepInterval)
        );
    }
}
