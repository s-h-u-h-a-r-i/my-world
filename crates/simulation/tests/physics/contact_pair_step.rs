use glam::DVec3;
use simulation::physics::{
    contact::{Collider, ConvexGeometry, Restitution, advance_pair},
    rigid_bodies::{LinearMotion, RigidBodyState},
};

fn body(mass_kg: f64, position_metres: DVec3, velocity_metres_per_second: DVec3) -> RigidBodyState {
    let motion = LinearMotion::new(position_metres, velocity_metres_per_second).unwrap();
    RigidBodyState::new(mass_kg, motion).unwrap()
}

#[test]
fn sphere_and_box_exchange_normal_velocities_and_finish_the_step() {
    // First touch occurs with the sphere centre at x = -2 m, one second in.
    // Equal masses exchange their normal velocities in a perfectly elastic impact.
    let sphere = Collider::new(ConvexGeometry::sphere(1.0).unwrap());
    let cuboid = Collider::new(ConvexGeometry::cuboid(DVec3::ONE).unwrap());
    let first = body(2.0, -DVec3::X * 4.0, DVec3::X * 2.0);
    let second = body(2.0, DVec3::ZERO, DVec3::ZERO);
    let elapsed_seconds = 2.0;
    let result = advance_pair(
        first,
        &sphere,
        second,
        &cuboid,
        Restitution::PERFECTLY_ELASTIC,
        elapsed_seconds,
    )
    .unwrap();

    let contact = result.contact.unwrap();
    let tolerance = 1e-6;
    assert!((contact.fraction * elapsed_seconds - 1.0).abs() < tolerance);
    assert!(
        contact
            .normal_toward_first
            .abs_diff_eq(-DVec3::X, tolerance)
    );
    assert!(
        result
            .first
            .motion()
            .position_metres()
            .abs_diff_eq(-DVec3::X * 2.0, tolerance)
    );
    assert!(
        result
            .second
            .motion()
            .position_metres()
            .abs_diff_eq(DVec3::X * 2.0, tolerance)
    );
    assert!(
        result
            .first
            .motion()
            .velocity_metres_per_second()
            .abs_diff_eq(DVec3::ZERO, tolerance)
    );
    assert!(
        result
            .second
            .motion()
            .velocity_metres_per_second()
            .abs_diff_eq(DVec3::X * 2.0, tolerance)
    );
}

fn sphere(radius_metres: f64) -> Collider {
    Collider::new(ConvexGeometry::sphere(radius_metres).unwrap())
}

#[test]
fn advances_to_impact_and_uses_the_new_velocities_for_the_rest_of_the_step() {
    let first = body(2.0, DVec3::X * -3.0, DVec3::X * 2.0);
    let second = body(2.0, DVec3::X * 3.0, DVec3::X * -2.0);
    let elapsed = 1.5;
    let result = advance_pair(
        first,
        &sphere(1.0),
        second,
        &sphere(1.0),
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
    let first = body(2.0, DVec3::X * -3.0, DVec3::X * -2.0);
    let second = body(2.0, DVec3::X * 3.0, DVec3::X * 2.0);
    let result = advance_pair(
        first,
        &sphere(1.0),
        second,
        &sphere(1.0),
        Restitution::PERFECTLY_ELASTIC,
        1.0,
    )
    .unwrap();
    assert_eq!(result.contact, None);
    assert_eq!(result.first, body(2.0, DVec3::X * -5.0, DVec3::X * -2.0));
    assert_eq!(result.second, body(2.0, DVec3::X * 5.0, DVec3::X * 2.0));
}

#[test]
fn preserves_fractional_nanosecond_contact_timing() {
    let first = body(2.0, DVec3::X * -2e-9, DVec3::X * 2.0);
    let second = body(2.0, DVec3::X * 2e-9, DVec3::X * -2.0);
    let result = advance_pair(
        first,
        &sphere(1e-9),
        second,
        &sphere(1e-9),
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
fn fixed_steps_can_continue_through_the_collision() {
    let mut first = body(2.0, DVec3::X * -3.0, DVec3::X * 2.0);
    let mut second = body(2.0, DVec3::X * 3.0, DVec3::X * -2.0);
    let step = 0.01;
    let mut impacts = 0;
    for _ in 0..150 {
        let result = advance_pair(
            first,
            &sphere(1.0),
            second,
            &sphere(1.0),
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
