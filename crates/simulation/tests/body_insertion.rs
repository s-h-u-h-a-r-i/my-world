mod support;

use my_world_simulation::{Gravity, Simulation, SimulationError};
use support::body;

#[test]
fn keeps_existing_ids_when_runtime_records_are_added() {
    let mut simulation = Simulation::new(Gravity::NEWTONIAN);
    let first = simulation
        .insert_bodies(std::iter::once(body(2.0, 0.0, 0.0)))
        .unwrap()[0];
    let later = simulation.insert_bodies(vec![body(3.0, 2.0, 0.0)]).unwrap()[0];

    assert_ne!(first, later);
    assert_eq!(simulation.bodies().len(), 2);
    assert_eq!(simulation.sample(first).unwrap().mass_kg, 2.0);
    assert_eq!(simulation.sample(later).unwrap().mass_kg, 3.0);
}

#[test]
fn rejects_an_entire_invalid_batch_or_coincident_position() {
    let mut simulation = Simulation::new(Gravity::NEWTONIAN);
    let id = simulation.insert_bodies([body(2.0, 0.0, 0.0)]).unwrap()[0];
    let before = simulation.sample(id);

    assert_eq!(
        simulation.insert_bodies([body(3.0, 2.0, 0.0), body(0.0, 4.0, 0.0)]),
        Err(SimulationError::InvalidBody { index: 1 }),
    );
    assert_eq!(
        simulation.insert_bodies([body(3.0, 0.0, 0.0)]),
        Err(SimulationError::CoincidentBodies),
    );
    assert_eq!(simulation.bodies().len(), 1);
    assert_eq!(simulation.sample(id), before);
}
