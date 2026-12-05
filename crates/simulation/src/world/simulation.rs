use crate::{
    BodyId, BodyInput, BodySample, Gravity, SimulationError, Vector3,
    physics::velocity_verlet::{drift, half_kick},
};

pub struct Simulation {
    bodies: Vec<BodySample>,
    elapsed_seconds: f64,
    gravity: Gravity,
}

impl Simulation {
    pub fn new(gravity: Gravity) -> Self {
        Self {
            bodies: Vec::new(),
            elapsed_seconds: 0.0,
            gravity,
        }
    }

    pub fn sample(&self, id: BodyId) -> Option<BodySample> {
        self.bodies.get(id.0).copied()
    }

    pub fn bodies(&self) -> impl ExactSizeIterator<Item = (BodyId, BodySample)> + '_ {
        self.bodies
            .iter()
            .copied()
            .enumerate()
            .map(|(index, sample)| (BodyId(index), sample))
    }

    pub fn elapsed_seconds(&self) -> f64 {
        self.elapsed_seconds
    }

    pub fn insert_bodies(
        &mut self,
        inputs: impl IntoIterator<Item = BodyInput>,
    ) -> Result<Vec<BodyId>, SimulationError> {
        let mut candidate = self.bodies.clone();
        let start = candidate.len();
        for (index, input) in inputs.into_iter().enumerate() {
            if !input.is_valid() {
                return Err(SimulationError::InvalidBody { index });
            }
            candidate.push(BodySample::from_input(input));
        }

        if candidate.len() == start {
            return Ok(Vec::new());
        }

        self.refresh_forces(&mut candidate)?;
        let ids = (start..candidate.len()).map(BodyId).collect();
        self.bodies = candidate;
        Ok(ids)
    }

    pub fn advance(&mut self, step_seconds: f64) -> Result<(), SimulationError> {
        if !step_seconds.is_finite() || step_seconds <= 0.0 {
            return Err(SimulationError::InvalidTimeStep);
        }
        let next_time = self.elapsed_seconds + step_seconds;
        if !next_time.is_finite() || next_time <= self.elapsed_seconds {
            return Err(SimulationError::NumericalOverflow);
        }

        let mut candidate = self.bodies.clone();
        for body in &mut candidate {
            body.velocity_mps = half_kick(body.velocity_mps, body.acceleration_mps2, step_seconds);
            body.position_m = drift(body.position_m, body.velocity_mps, step_seconds);
            if !body.position_m.is_finite() || !body.velocity_mps.is_finite() {
                return Err(SimulationError::NumericalOverflow);
            }
        }

        self.refresh_forces(&mut candidate)?;
        for body in &mut candidate {
            body.velocity_mps = half_kick(body.velocity_mps, body.acceleration_mps2, step_seconds);
            if !body.velocity_mps.is_finite() {
                return Err(SimulationError::NumericalOverflow);
            }
        }

        self.bodies = candidate;
        self.elapsed_seconds = next_time;
        Ok(())
    }

    fn refresh_forces(&self, bodies: &mut [BodySample]) -> Result<(), SimulationError> {
        for body in &mut *bodies {
            body.net_force_n = Vector3::ZERO;
        }

        for index in 0..bodies.len() {
            let (through_current, remaining) = bodies.split_at_mut(index + 1);
            let body = &mut through_current[index];
            for neighbor in remaining {
                let displacement = body.position_m.displacement_to(neighbor.position_m);
                let force = self
                    .gravity
                    .force_on(body.mass_kg, neighbor.mass_kg, displacement)?;
                body.net_force_n = body.net_force_n.plus(force);
                neighbor.net_force_n = neighbor.net_force_n.plus(force.scaled(-1.0));
            }
        }

        for body in bodies {
            body.acceleration_mps2 = body.net_force_n.divide_by(body.mass_kg);
            if !body.net_force_n.is_finite() || !body.acceleration_mps2.is_finite() {
                return Err(SimulationError::NumericalOverflow);
            }
        }

        Ok(())
    }
}
