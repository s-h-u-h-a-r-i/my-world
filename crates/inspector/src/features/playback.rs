use simulation::Simulation;

pub mod controls;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlaybackAction {
    Step,
}

pub fn handle_action(simulation: &mut Simulation, action: PlaybackAction) {
    match action {
        PlaybackAction::Step => simulation.tick(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn step_advances_simulation_by_one_tick() {
        let mut simulation = Simulation::default();

        handle_action(&mut simulation, PlaybackAction::Step);

        assert_eq!(simulation.clock().elapsed_minutes(), 1);
    }
}
