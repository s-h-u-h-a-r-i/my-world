mod support;

use my_world_simulation::{Gravity, Position3, Simulation, SimulationError, Vector3};
use support::body;

#[test]
fn an_empty_world_advances_and_a_lone_body_coasts() {
    let mut simulation = Simulation::new(Gravity::NEWTONIAN);
    assert_eq!(simulation.bodies().len(), 0);
    simulation.advance(1.0).unwrap();
    let id = simulation.insert_bodies([body(2.0, 0.0, 3.0)]).unwrap()[0];

    simulation.advance(2.0).unwrap();

    let sample = simulation.sample(id).unwrap();
    assert_eq!(simulation.elapsed_seconds(), 3.0);
    assert_eq!(sample.position_m, Position3::new(6.0, 0.0, 0.0));
    assert_eq!(sample.velocity_mps, Vector3::new(3.0, 0.0, 0.0));
    assert_eq!(sample.net_force_n, Vector3::ZERO);
}

#[test]
fn mutual_gravity_moves_both_masses_and_conserves_momentum() {
    let mut simulation = Simulation::new(Gravity::NEWTONIAN);
    let ids = simulation
        .insert_bodies([body(2e10, 0.0, 0.0), body(3e10, 2.0, 0.0)])
        .unwrap();

    simulation.advance(0.5).unwrap();

    let left = simulation.sample(ids[0]).unwrap();
    let right = simulation.sample(ids[1]).unwrap();
    assert!((left.position_m.x - 0.0625715625).abs() < 1e-12);
    assert!((right.position_m.x - 1.958285625).abs() < 1e-12);
    assert!(left.velocity_mps.x > 0.0 && right.velocity_mps.x < 0.0);
    assert!((left.velocity_mps.x + 1.5 * right.velocity_mps.x).abs() < 1e-12);
}

#[test]
fn a_failed_step_leaves_the_bodies_and_time_unchanged() {
    let mut simulation = Simulation::new(Gravity::NEWTONIAN);
    let id = simulation
        .insert_bodies([body(2.0, 0.0, f64::MAX)])
        .unwrap()[0];
    let before = simulation.sample(id);

    assert_eq!(
        simulation.advance(0.0),
        Err(SimulationError::InvalidTimeStep)
    );
    assert_eq!(
        simulation.advance(2.0),
        Err(SimulationError::NumericalOverflow)
    );
    assert_eq!(simulation.sample(id), before);
    assert_eq!(simulation.elapsed_seconds(), 0.0);
}
