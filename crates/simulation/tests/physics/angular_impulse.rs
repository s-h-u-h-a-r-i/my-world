use std::f64::consts::FRAC_PI_2;

use glam::{DQuat, DVec3};
use simulation::physics::rigid_bodies::{
    AngularMotion, ImpulseError, LinearMotion, PrincipalInertia, RigidBodyState,
    apply_impulse_at_point,
};

const MASS_KG: f64 = 2.0;
const CENTRE_METRES: DVec3 = DVec3::new(3.0, 4.0, 5.0);
const INITIAL_VELOCITY_METRES_PER_SECOND: DVec3 = DVec3::new(1.0, 0.0, 0.0);
const PRINCIPAL_MOMENTS_KG_METRES_SQUARED: DVec3 = DVec3::new(2.0, 4.0, 5.0);
const IMPULSE_NEWTON_SECONDS: DVec3 = DVec3::new(6.0, 0.0, 0.0);

fn linear_body() -> RigidBodyState {
    let linear_motion =
        LinearMotion::new(CENTRE_METRES, INITIAL_VELOCITY_METRES_PER_SECOND).unwrap();
    RigidBodyState::new(MASS_KG, linear_motion).unwrap()
}

fn rotating_body(orientation: DQuat, angular_momentum: DVec3) -> RigidBodyState {
    let inertia = PrincipalInertia::new(PRINCIPAL_MOMENTS_KG_METRES_SQUARED).unwrap();
    let angular_motion = AngularMotion::new(inertia, orientation, angular_momentum).unwrap();
    linear_body().with_angular_motion(angular_motion)
}

#[test]
fn offset_impulse_adds_spin_with_the_same_linear_velocity_change_as_a_centred_impulse() {
    let body = rotating_body(DQuat::IDENTITY, DVec3::ZERO);
    let centred = apply_impulse_at_point(body, CENTRE_METRES, IMPULSE_NEWTON_SECONDS).unwrap();
    let offset =
        apply_impulse_at_point(body, CENTRE_METRES + DVec3::Y * 2.0, IMPULSE_NEWTON_SECONDS)
            .unwrap();

    for result in [centred, offset] {
        assert_eq!(result.motion().position_metres(), CENTRE_METRES);
        assert_eq!(result.motion().velocity_metres_per_second(), DVec3::X * 4.0);
        assert_eq!(
            result.angular_motion().unwrap().orientation(),
            DQuat::IDENTITY
        );
    }
    assert_eq!(
        centred
            .angular_motion()
            .unwrap()
            .angular_velocity_radians_per_second(),
        DVec3::ZERO
    );

    let spin = offset.angular_motion().unwrap();
    // A 6 N s impulse along +X applied 2 m along +Y adds -12 kg m²/s about Z.
    assert_eq!(
        spin.angular_momentum_kg_metres_squared_per_second(),
        -DVec3::Z * 12.0
    );
    assert_eq!(spin.angular_velocity_radians_per_second(), -DVec3::Z * 2.4);
}

#[test]
fn uses_body_frame_inertia_and_preserves_existing_spin_on_a_centred_impulse() {
    let orientation = DQuat::from_rotation_z(FRAC_PI_2);
    let angular_momentum = DVec3::X * 8.0;
    let body = rotating_body(orientation, angular_momentum);
    let initial_spin = body.angular_motion().unwrap();
    let result = apply_impulse_at_point(body, CENTRE_METRES, IMPULSE_NEWTON_SECONDS).unwrap();
    let spin = result.angular_motion().unwrap();

    assert_eq!(spin, initial_spin);
    // A quarter turn about Z aligns the local Y principal axis with the world X axis.
    assert!(
        spin.angular_velocity_radians_per_second()
            .abs_diff_eq(DVec3::X * 2.0, 1e-12)
    );
}

#[test]
fn rejects_invalid_impulse_inputs_and_a_body_without_angular_state() {
    let body = rotating_body(DQuat::IDENTITY, DVec3::ZERO);
    assert_eq!(
        apply_impulse_at_point(body, DVec3::splat(f64::NAN), IMPULSE_NEWTON_SECONDS),
        Err(ImpulseError::NonFiniteInput)
    );
    assert_eq!(
        apply_impulse_at_point(body, CENTRE_METRES, DVec3::splat(f64::INFINITY)),
        Err(ImpulseError::NonFiniteInput)
    );
    assert_eq!(
        apply_impulse_at_point(linear_body(), CENTRE_METRES, IMPULSE_NEWTON_SECONDS),
        Err(ImpulseError::MissingAngularMotion)
    );
}
