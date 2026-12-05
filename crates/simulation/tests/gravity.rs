mod support;

use my_world_simulation::{Gravity, Position3, Simulation, Vector3};
use support::body;

const G: f64 = 6.67430e-11;

#[test]
fn a_later_insertion_updates_the_sum_of_forces_on_every_body() {
    let mut simulation = Simulation::new(Gravity::NEWTONIAN);
    let ids = simulation
        .insert_bodies([body(2.0, 0.0, 0.0), body(3.0, 2.0, 0.0)])
        .unwrap();
    let later = simulation.insert_bodies([body(5.0, 4.0, 0.0)]).unwrap()[0];

    for (id, expected) in [(ids[0], 2.125), (ids[1], 2.25), (later, -4.375)] {
        let sample = simulation.sample(id).unwrap();
        assert_scaled(sample.net_force_n.x, expected);
        assert_scaled(sample.acceleration_mps2.x, expected / sample.mass_kg);
    }
}

#[test]
fn force_follows_the_displacement_and_obeys_the_inverse_square_law() {
    let force_at = |scale: f64| {
        let mut simulation = Simulation::new(Gravity::NEWTONIAN);
        let mut distant = body(3.0, 0.0, 0.0);
        distant.position_m = Position3::new(2.0 * scale, 3.0 * scale, 6.0 * scale);
        let ids = simulation
            .insert_bodies([body(2.0, 0.0, 0.0), distant])
            .unwrap();
        let force = simulation.sample(ids[0]).unwrap().net_force_n;
        assert_eq!(
            simulation.sample(ids[1]).unwrap().net_force_n,
            Vector3::new(-force.x, -force.y, -force.z),
        );
        force
    };

    let near = force_at(1.0);
    let far = force_at(2.0);
    assert_scaled(near.x, 12.0 / 343.0);
    assert_scaled(near.y, 18.0 / 343.0);
    assert_scaled(near.z, 36.0 / 343.0);
    assert_scaled(far.x, near.x / (4.0 * G));
}

fn assert_scaled(actual: f64, expected_in_units_of_g: f64) {
    let actual_in_units_of_g = actual / G;
    assert!(
        (actual_in_units_of_g - expected_in_units_of_g).abs() < 1e-12,
        "expected {expected_in_units_of_g}, got {actual_in_units_of_g}",
    );
}
