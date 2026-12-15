use bevy_ecs::prelude::{Schedule, World};

mod clock;

pub use clock::GameClock;

use clock::advance_clock;

pub struct Simulation {
    world: World,
    schedule: Schedule,
}

impl Simulation {
    pub fn new() -> Self {
        let mut world = World::new();
        let mut schedule = Schedule::default();

        world.insert_resource(GameClock::default());

        schedule.add_systems(advance_clock);

        Self { world, schedule }
    }

    pub fn tick(&mut self) {
        self.schedule.run(&mut self.world);
    }

    pub fn clock(&self) -> &GameClock {
        self.world.resource::<GameClock>()
    }
}

impl Default for Simulation {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn simulation_starts_at_midnight() {
        let simulation = Simulation::new();

        assert_eq!(simulation.clock().elapsed_minutes(), 0);
    }

    #[test]
    fn tick_advances_clock_by_one_minute() {
        let mut simulation = Simulation::new();

        simulation.tick();

        assert_eq!(simulation.clock().elapsed_minutes(), 1);
    }

    #[test]
    fn simulation_advances_one_day() {
        let mut simulation = Simulation::new();

        for _ in 0..GameClock::MINUTES_PER_DAY {
            simulation.tick();
        }

        assert_eq!(simulation.clock().day(), 2);
        assert_eq!(simulation.clock().hour(), 0);
        assert_eq!(simulation.clock().minute(), 0);
    }
}
