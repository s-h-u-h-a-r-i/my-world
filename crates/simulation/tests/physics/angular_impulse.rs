use std::f64::consts::FRAC_PI_2;

use glam::{DQuat, DVec3};
use simulation::physics::{
    Orientation,
    rigid_bodies::{
        AngularMotion, InvalidPointImpulse, PointImpulse, PrincipalInertia, RotatingBodyState,
    },
};

use super::fixtures::body;

const MASS_KG: f64 = 2.0;
const CENTRE_METRES: DVec3 = DVec3::new(3.0, 4.0, 5.0);
const INITIAL_VELOCITY_METRES_PER_SECOND: DVec3 = DVec3::new(1.0, 0.0, 0.0);
const PRINCIPAL_MOMENTS_KG_METRES_SQUARED: DVec3 = DVec3::new(2.0, 4.0, 5.0);
const IMPULSE_NEWTON_SECONDS: DVec3 = DVec3::new(6.0, 0.0, 0.0);

fn rotating_body(orientation: Orientation, angular_momentum: DVec3) -> RotatingBodyState {
    let inertia = PrincipalInertia::new(PRINCIPAL_MOMENTS_KG_METRES_SQUARED).unwrap();
    let angular_motion = AngularMotion::new(inertia, orientation, angular_momentum).unwrap();
    body(MASS_KG, CENTRE_METRES, INITIAL_VELOCITY_METRES_PER_SECOND)
        .with_angular_motion(angular_motion)
}

#[test]
fn offset_impulse_adds_spin_with_the_same_linear_velocity_change_as_a_centred_impulse() {
    let body = rotating_body(Orientation::IDENTITY, DVec3::ZERO);
    let centred = PointImpulse::new(CENTRE_METRES, IMPULSE_NEWTON_SECONDS)
        .unwrap()
        .apply_to(body)
        .unwrap();
    let offset = PointImpulse::new(CENTRE_METRES + DVec3::Y * 2.0, IMPULSE_NEWTON_SECONDS)
        .unwrap()
        .apply_to(body)
        .unwrap();

    for result in [centred, offset] {
        assert_eq!(
            result.linear_body().motion().position_metres(),
            CENTRE_METRES
        );
        assert_eq!(
            result.linear_body().motion().velocity_metres_per_second(),
            DVec3::X * 4.0
        );
        assert_eq!(result.angular_motion().orientation(), Orientation::IDENTITY);
    }
    assert_eq!(
        centred
            .angular_motion()
            .angular_velocity_radians_per_second(),
        DVec3::ZERO
    );

    let spin = offset.angular_motion();
    // A 6 N s impulse along +X applied 2 m along +Y adds -12 kg m²/s about Z.
    assert_eq!(
        spin.angular_momentum_kg_metres_squared_per_second(),
        -DVec3::Z * 12.0
    );
    assert_eq!(spin.angular_velocity_radians_per_second(), -DVec3::Z * 2.4);
}

#[test]
fn uses_body_frame_inertia_and_preserves_existing_spin_on_a_centred_impulse() {
    let orientation = Orientation::new(DQuat::from_rotation_z(FRAC_PI_2)).unwrap();
    let angular_momentum = DVec3::X * 8.0;
    let body = rotating_body(orientation, angular_momentum);
    let initial_spin = body.angular_motion();
    let result = PointImpulse::new(CENTRE_METRES, IMPULSE_NEWTON_SECONDS)
        .unwrap()
        .apply_to(body)
        .unwrap();
    let spin = result.angular_motion();

    assert_eq!(spin, initial_spin);
    // A quarter turn about Z aligns the local Y principal axis with the world X axis.
    assert!(
        spin.angular_velocity_radians_per_second()
            .abs_diff_eq(DVec3::X * 2.0, 1e-12)
    );
}

#[test]
fn rejects_invalid_impulse_inputs() {
    assert_eq!(
        PointImpulse::new(DVec3::splat(f64::NAN), IMPULSE_NEWTON_SECONDS),
        Err(InvalidPointImpulse)
    );
    assert_eq!(
        PointImpulse::new(CENTRE_METRES, DVec3::splat(f64::INFINITY)),
        Err(InvalidPointImpulse)
    );
}

#[test]
fn a_zero_impulse_leaves_the_body_unchanged_even_at_a_distant_point() {
    let spin = rotating_body(Orientation::IDENTITY, DVec3::Z).angular_motion();
    let position_metres = -DVec3::X * f64::MAX;
    let body = body(MASS_KG, position_metres, DVec3::ZERO).with_angular_motion(spin);

    // J = 0 gives zero change in both linear and angular momentum, regardless of r.
    assert_eq!(
        PointImpulse::new(DVec3::X * f64::MAX, DVec3::ZERO)
            .unwrap()
            .apply_to(body),
        Ok(body)
    );
}
#[test]
fn out_of_range_impulse_preserves_the_motion_error() {
    use simulation::physics::rigid_bodies::{LinearMotion, MotionError, RigidBodyState};
    use std::error::Error;

    let motion = LinearMotion::new(DVec3::ZERO, DVec3::ZERO).unwrap();
    let light_body = RigidBodyState::new(0.5, motion)
        .unwrap()
        .with_angular_motion(rotating_body(Orientation::IDENTITY, DVec3::ZERO).angular_motion());
    let impulse = PointImpulse::new(DVec3::ZERO, DVec3::X * f64::MAX).unwrap();
    let error = impulse.apply_to(light_body).unwrap_err();

    assert!(
        error
            .source()
            .is_some_and(|cause| cause.is::<MotionError>())
    );
}
