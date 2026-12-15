use bevy_ecs::prelude::{ResMut, Resource};

#[derive(Resource, Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct GameClock {
    elapsed_minutes: u64,
}

impl GameClock {
    pub const MINUTES_PER_HOUR: u64 = 60;
    pub const HOURS_PER_DAY: u64 = 24;
    pub const MINUTES_PER_DAY: u64 = Self::MINUTES_PER_HOUR * Self::HOURS_PER_DAY;

    pub fn elapsed_minutes(&self) -> u64 {
        self.elapsed_minutes
    }

    pub fn advance(&mut self, minutes: u64) {
        self.elapsed_minutes += minutes;
    }

    pub fn day(&self) -> u64 {
        self.elapsed_minutes / Self::MINUTES_PER_DAY + 1
    }

    pub fn hour(&self) -> u8 {
        let total_hours = self.elapsed_minutes / Self::MINUTES_PER_HOUR;
        let current_hour = total_hours % Self::HOURS_PER_DAY;

        current_hour as u8
    }

    pub fn minute(&self) -> u8 {
        (self.elapsed_minutes % Self::MINUTES_PER_HOUR) as u8
    }
}

pub(crate) fn advance_clock(mut clock: ResMut<GameClock>) {
    clock.advance(1);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_clock_starts_at_midnight() {
        let clock = GameClock::default();

        assert_eq!(clock.elapsed_minutes(), 0);
        assert_eq!(clock.day(), 1);
        assert_eq!(clock.hour(), 0);
        assert_eq!(clock.minute(), 0);
    }

    #[test]
    fn clock_advances_across_midnight() {
        let mut clock = GameClock::default();

        clock.advance(GameClock::MINUTES_PER_DAY);

        assert_eq!(clock.day(), 2);
        assert_eq!(clock.hour(), 0);
        assert_eq!(clock.minute(), 0);
    }

    #[test]
    fn clock_reports_elapsed_hours_and_minutes() {
        let mut clock = GameClock::default();

        clock.advance(10 * GameClock::MINUTES_PER_HOUR + 37);

        assert_eq!(clock.elapsed_minutes(), 637);
        assert_eq!(clock.day(), 1);
        assert_eq!(clock.hour(), 10);
        assert_eq!(clock.minute(), 37);
    }

    #[test]
    fn clock_accumulates_multiple_advances() {
        let mut clock = GameClock::default();

        clock.advance(30);
        clock.advance(15);
        clock.advance(15);

        assert_eq!(clock.elapsed_minutes(), 60);
        assert_eq!(clock.day(), 1);
        assert_eq!(clock.hour(), 1);
        assert_eq!(clock.minute(), 0);
    }

    #[test]
    fn clock_tracks_multiple_days() {
        let mut clock = GameClock::default();

        clock.advance(2 * GameClock::MINUTES_PER_DAY + GameClock::MINUTES_PER_HOUR + 42);

        assert_eq!(clock.elapsed_minutes(), 2982);
        assert_eq!(clock.day(), 3);
        assert_eq!(clock.hour(), 1);
        assert_eq!(clock.minute(), 42);
    }

    #[test]
    fn clock_rolls_over_from_2359_to_midnight() {
        let mut clock = GameClock::default();

        clock.advance(GameClock::MINUTES_PER_DAY - 1);

        assert_eq!(clock.day(), 1);
        assert_eq!(clock.hour(), 23);
        assert_eq!(clock.minute(), 59);

        clock.advance(1);

        assert_eq!(clock.day(), 2);
        assert_eq!(clock.hour(), 0);
        assert_eq!(clock.minute(), 0);
    }
}
