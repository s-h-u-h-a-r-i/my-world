use glam::DVec3;
use simulation::physics::{
    contact::{PairStepError, Restitution, SphereSweepError, advance_sphere_pair},
    rigid_bodies::{LinearMotion, RigidBodyState},
};

fn body(mass_kg: f64, x: f64, speed: f64) -> RigidBodyState {
    RigidBodyState::new(
        mass_kg,
        LinearMotion::new(DVec3::X * x, DVec3::X * speed).unwrap(),
    )
    .unwrap()
}

#[test]
fn advances_to_impact_and_uses_the_new_velocities_for_the_rest_of_the_step() {
    let first = body(2.0, -3.0, 2.0);
    let second = body(2.0, 3.0, -2.0);
    let elapsed = 1.5;
    let result = advance_sphere_pair(
        first,
        1.0,
        second,
        1.0,
        Restitution::PERFECTLY_ELASTIC,
        elapsed,
    )
    .unwrap();

    let contact = result.contact.unwrap();
    assert!((contact.fraction * elapsed - 1.0).abs() < 1e-12);
    assert!(contact.normal_toward_first.abs_diff_eq(-DVec3::X, 1e-12));
    assert!(
        result
            .first
            .motion()
            .position_metres()
            .abs_diff_eq(-DVec3::X * 2.0, 1e-12)
    );
    assert!(
        result
            .second
            .motion()
            .position_metres()
            .abs_diff_eq(DVec3::X * 2.0, 1e-12)
    );
    assert_eq!(
        result.first.motion().velocity_metres_per_second(),
        -DVec3::X * 2.0
    );
    assert_eq!(
        result.second.motion().velocity_metres_per_second(),
        DVec3::X * 2.0
    );
}

#[test]
fn advances_the_full_step_when_there_is_no_contact() {
    let first = body(2.0, -3.0, -2.0);
    let second = body(2.0, 3.0, 2.0);
    let result =
        advance_sphere_pair(first, 1.0, second, 1.0, Restitution::PERFECTLY_ELASTIC, 1.0).unwrap();
    assert_eq!(result.contact, None);
    assert_eq!(result.first, body(2.0, -5.0, -2.0));
    assert_eq!(result.second, body(2.0, 5.0, 2.0));
}

#[test]
fn preserves_fractional_nanosecond_contact_timing() {
    let first = body(2.0, -2e-9, 2.0);
    let second = body(2.0, 2e-9, -2.0);
    let result = advance_sphere_pair(
        first,
        1e-9,
        second,
        1e-9,
        Restitution::PERFECTLY_ELASTIC,
        1e-9,
    )
    .unwrap();

    assert!((result.contact.unwrap().fraction - 0.5).abs() < 1e-12);
    assert!(
        result
            .first
            .motion()
            .position_metres()
            .abs_diff_eq(-DVec3::X * 2e-9, 1e-21)
    );
    assert!(
        result
            .second
            .motion()
            .position_metres()
            .abs_diff_eq(DVec3::X * 2e-9, 1e-21)
    );
}

#[test]
fn rejects_an_invalid_radius_even_when_the_bodies_are_separating() {
    let first = body(2.0, -3.0, -2.0);
    let second = body(2.0, 3.0, 2.0);
    let elapsed = 1.0;
    assert_eq!(
        advance_sphere_pair(
            first,
            1.0,
            second,
            0.0,
            Restitution::PERFECTLY_ELASTIC,
            elapsed
        ),
        Err(PairStepError::Sweep(SphereSweepError::InvalidRadius))
    );
}

#[test]
fn fixed_steps_can_continue_through_the_collision() {
    let mut first = body(2.0, -3.0, 2.0);
    let mut second = body(2.0, 3.0, -2.0);
    let step = 0.01;
    let mut impacts = 0;
    for _ in 0..150 {
        let result = advance_sphere_pair(
            first,
            1.0,
            second,
            1.0,
            Restitution::PERFECTLY_ELASTIC,
            step,
        )
        .unwrap();
        if result.first.motion().velocity_metres_per_second()
            != first.motion().velocity_metres_per_second()
        {
            impacts += 1;
        }
        first = result.first;
        second = result.second;
    }
    assert_eq!(impacts, 1);
    assert!(
        first
            .motion()
            .position_metres()
            .abs_diff_eq(-DVec3::X * 2.0, 1e-12)
    );
    assert!(
        second
            .motion()
            .position_metres()
            .abs_diff_eq(DVec3::X * 2.0, 1e-12)
    );
}
