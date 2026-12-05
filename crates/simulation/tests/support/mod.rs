use my_world_simulation::{BodyInput, Position3, Vector3};

pub fn body(mass_kg: f64, x_m: f64, vx_mps: f64) -> BodyInput {
    BodyInput {
        mass_kg,
        position_m: Position3::new(x_m, 0.0, 0.0),
        velocity_mps: Vector3::new(vx_mps, 0.0, 0.0),
    }
}
