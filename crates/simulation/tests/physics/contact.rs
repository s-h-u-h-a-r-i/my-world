use glam::DVec3;
use simulation::physics::contact::{
    ContactNormal, InvalidContactNormal, Restitution, resolve_normal_impact,
};

use super::fixtures::body;

#[test]
fn impact_conserves_momentum_and_matches_restitution() {
    let first_initial = DVec3::X * 2.0;
    let second_initial = -DVec3::X;
    let first = body(2.0, DVec3::ZERO, first_initial);
    let second = body(1.0, DVec3::ZERO, second_initial);

    let normal = ContactNormal::new(-DVec3::X).unwrap();
    for (restitution, first_speed, second_speed, impulse) in [
        (Restitution::NO_NORMAL_REBOUND, 1.0, 1.0, 2.0),
        (Restitution::new(0.5).unwrap(), 0.5, 2.0, 3.0),
        (Restitution::PERFECTLY_ELASTIC, 0.0, 3.0, 4.0),
    ] {
        let response = resolve_normal_impact(&first, &second, normal, restitution).unwrap();

        let first_final = response.first_velocity_metres_per_second;
        let second_final = response.second_velocity_metres_per_second;
        let impulse_on_first = response.impulse_on_first_newton_seconds;
        assert_eq!(first_final, DVec3::X * first_speed);
        assert_eq!(second_final, DVec3::X * second_speed);
        assert_eq!(impulse_on_first, -DVec3::X * impulse);
        assert_eq!(
            (first_final - first_initial) * first.mass_kg(),
            impulse_on_first
        );
        assert_eq!(
            (second_final - second_initial) * second.mass_kg(),
            -impulse_on_first
        );
        assert_eq!(
            first_final * first.mass_kg() + second_final * second.mass_kg(),
            DVec3::X * 3.0
        );
    }
}

#[test]
fn separating_bodies_keep_their_velocities() {
    let first = body(2.0, DVec3::ZERO, -DVec3::X);
    let second = body(1.0, DVec3::ZERO, DVec3::X);
    let normal = ContactNormal::new(-DVec3::X).unwrap();
    let response =
        resolve_normal_impact(&first, &second, normal, Restitution::PERFECTLY_ELASTIC).unwrap();

    assert_eq!(response.impulse_on_first_newton_seconds, DVec3::ZERO);
    assert_eq!(response.first_velocity_metres_per_second, -DVec3::X);
    assert_eq!(response.second_velocity_metres_per_second, DVec3::X);
}

#[test]
fn elastic_impact_exchanges_velocities_at_the_smallest_positive_mass() {
    let mass_kg = f64::from_bits(1);
    let first = body(mass_kg, DVec3::ZERO, DVec3::X);
    let second = body(mass_kg, DVec3::ZERO, DVec3::ZERO);
    let normal = ContactNormal::new(-DVec3::X).unwrap();
    let response =
        resolve_normal_impact(&first, &second, normal, Restitution::PERFECTLY_ELASTIC).unwrap();

    // Equal masses exchange normal velocities, so the impulse on the first
    // body is its mass in kg times its velocity change of -1 m/s.
    assert_eq!(
        response.impulse_on_first_newton_seconds,
        -DVec3::X * mass_kg
    );
    assert_eq!(response.first_velocity_metres_per_second, DVec3::ZERO);
    assert_eq!(response.second_velocity_metres_per_second, DVec3::X);
}

#[test]
fn elastic_impact_exchanges_velocities_even_when_impulse_rounds_to_zero() {
    let mass_kg = f64::from_bits(1);
    let incoming_velocity = DVec3::X * 0.25;
    let first = body(mass_kg, DVec3::ZERO, incoming_velocity);
    let second = body(mass_kg, DVec3::ZERO, DVec3::ZERO);
    let normal = ContactNormal::new(-DVec3::X).unwrap();
    let response =
        resolve_normal_impact(&first, &second, normal, Restitution::PERFECTLY_ELASTIC).unwrap();

    assert_eq!(response.impulse_on_first_newton_seconds, DVec3::ZERO);
    assert_eq!(response.first_velocity_metres_per_second, DVec3::ZERO);
    assert_eq!(
        response.second_velocity_metres_per_second,
        incoming_velocity
    );
}

#[test]
fn frictionless_contact_preserves_tangential_velocity() {
    let first = body(2.0, DVec3::ZERO, DVec3::new(2.0, 4.0, 0.0));
    let second = body(1.0, DVec3::ZERO, DVec3::new(-1.0, 0.0, 3.0));
    let restitution = Restitution::new(0.5).unwrap();
    let normal = ContactNormal::new(-DVec3::X * 2.0).unwrap();
    let response = resolve_normal_impact(&first, &second, normal, restitution).unwrap();

    assert_eq!(
        response.first_velocity_metres_per_second,
        DVec3::new(0.5, 4.0, 0.0)
    );
    assert_eq!(
        response.second_velocity_metres_per_second,
        DVec3::new(2.0, 0.0, 3.0)
    );
}

#[test]
fn rejects_invalid_contact_normals() {
    for normal in [DVec3::ZERO, DVec3::splat(f64::NAN)] {
        assert_eq!(ContactNormal::new(normal), Err(InvalidContactNormal));
    }
}

#[test]
fn finite_normals_work_even_when_their_length_is_unrepresentable() {
    let first = body(2.0, DVec3::ZERO, DVec3::X + DVec3::Y);
    let second = body(2.0, DVec3::ZERO, DVec3::ZERO);
    let diagonal = DVec3::new(-1.0, -1.0, 0.0);
    let normal = ContactNormal::new(diagonal * f64::MAX).unwrap();
    let response =
        resolve_normal_impact(&first, &second, normal, Restitution::PERFECTLY_ELASTIC).unwrap();

    // Equal masses exchange velocities when all incoming motion is normal to the impact.
    let tolerance_metres_per_second = 1e-12;
    assert!(
        response
            .first_velocity_metres_per_second
            .abs_diff_eq(DVec3::ZERO, tolerance_metres_per_second)
    );
    assert!(response.second_velocity_metres_per_second.abs_diff_eq(
        first.motion().velocity_metres_per_second(),
        tolerance_metres_per_second
    ));
}
