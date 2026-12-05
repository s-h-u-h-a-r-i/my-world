mod support;

use my_world_simulation::{BodyId, Gravity, Simulation, Star, StellarProperties, StellarType};
use support::body;

const WHITE_DWARF: StellarProperties = StellarProperties {
    radius_m: 7.0e6,
    effective_temperature_k: 10_000.0,
};

#[test]
fn a_white_dwarf_has_thermal_luminosity() {
    let mut simulation = Simulation::new(Gravity::NEWTONIAN);
    let id = insert_star_body(&mut simulation);
    let star = Star::new(id, StellarType::WhiteDwarf, WHITE_DWARF).unwrap();

    assert_eq!(star.body_id(), id);
    assert_eq!(star.stellar_type(), StellarType::WhiteDwarf);
    assert_eq!(star.properties(), WHITE_DWARF);
    let reference_watts = 3.491_545_297_095_442e23;
    assert!((star.luminosity_watts() / reference_watts - 1.0).abs() < 1e-12);
}

#[test]
fn doubling_radius_at_fixed_temperature_quadruples_luminosity() {
    let mut simulation = Simulation::new(Gravity::NEWTONIAN);
    let id = insert_star_body(&mut simulation);
    let small = Star::new(id, StellarType::WhiteDwarf, WHITE_DWARF).unwrap();
    let large = Star::new(
        id,
        StellarType::WhiteDwarf,
        StellarProperties {
            radius_m: 2.0 * WHITE_DWARF.radius_m,
            ..WHITE_DWARF
        },
    )
    .unwrap();

    assert!((large.luminosity_watts() / small.luminosity_watts() - 4.0).abs() < 1e-12);
}

#[test]
fn invalid_properties_and_unrepresentable_luminosity_are_rejected() {
    let mut simulation = Simulation::new(Gravity::NEWTONIAN);
    let id = insert_star_body(&mut simulation);
    for invalid in [
        StellarProperties {
            radius_m: 0.0,
            ..WHITE_DWARF
        },
        StellarProperties {
            effective_temperature_k: -1.0,
            ..WHITE_DWARF
        },
        StellarProperties {
            effective_temperature_k: f64::NAN,
            ..WHITE_DWARF
        },
        StellarProperties {
            radius_m: f64::MAX,
            ..WHITE_DWARF
        },
    ] {
        assert!(Star::new(id, StellarType::WhiteDwarf, invalid).is_none());
    }
}

fn insert_star_body(simulation: &mut Simulation) -> BodyId {
    simulation.insert_bodies([body(1.2e30, 0.0, 0.0)]).unwrap()[0]
}
