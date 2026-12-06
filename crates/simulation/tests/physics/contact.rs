use glam::DVec3;
use simulation::physics::{
    contact::{ImpactError, resolve_normal_impact},
    rigid_bodies::{InvalidMass, LinearMotion, RigidBodyState},
};

fn body(mass_kg: f64, velocity: DVec3) -> RigidBodyState {
    let motion = LinearMotion::new(DVec3::ZERO, velocity).unwrap();
    RigidBodyState::new(mass_kg, motion).unwrap()
}

#[test]
fn impact_conserves_momentum_and_matches_restitution() {
    let first_initial = DVec3::X * 2.0;
    let second_initial = -DVec3::X;
    let first = body(2.0, first_initial);
    let second = body(1.0, second_initial);

    for (restitution, first_speed, second_speed, impulse) in [
        (0.0, 1.0, 1.0, 2.0),
        (0.5, 0.5, 2.0, 3.0),
        (1.0, 0.0, 3.0, 4.0),
    ] {
        let response = resolve_normal_impact(&first, &second, -DVec3::X, restitution).unwrap();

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
    let first = body(2.0, -DVec3::X);
    let second = body(1.0, DVec3::X);
    let response = resolve_normal_impact(&first, &second, -DVec3::X, 1.0).unwrap();

    assert_eq!(response.impulse_on_first_newton_seconds, DVec3::ZERO);
    assert_eq!(response.first_velocity_metres_per_second, -DVec3::X);
    assert_eq!(response.second_velocity_metres_per_second, DVec3::X);
}

#[test]
fn frictionless_contact_preserves_tangential_velocity() {
    let first = body(2.0, DVec3::new(2.0, 4.0, 0.0));
    let second = body(1.0, DVec3::new(-1.0, 0.0, 3.0));
    let response = resolve_normal_impact(&first, &second, -DVec3::X * 2.0, 0.5).unwrap();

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
fn rejects_invalid_body_mass() {
    let motion = LinearMotion::new(DVec3::ZERO, DVec3::ZERO).unwrap();
    for mass in [0.0, -1.0, f64::NAN, f64::INFINITY] {
        assert_eq!(RigidBodyState::new(mass, motion), Err(InvalidMass));
    }
}

#[test]
fn rejects_invalid_contact_inputs() {
    let first = body(2.0, DVec3::X);
    let second = body(1.0, -DVec3::X);

    for normal in [DVec3::ZERO, DVec3::splat(f64::NAN)] {
        assert_eq!(
            resolve_normal_impact(&first, &second, normal, 1.0),
            Err(ImpactError::InvalidNormal)
        );
    }
    for restitution in [-0.1, 1.1, f64::NAN] {
        assert_eq!(
            resolve_normal_impact(&first, &second, -DVec3::X, restitution),
            Err(ImpactError::InvalidRestitution)
        );
    }
}
