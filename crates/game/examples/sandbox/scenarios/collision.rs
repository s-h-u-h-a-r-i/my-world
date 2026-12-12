use bevy::math::DVec3;
use simulation::physics::{
    StepInterval,
    contact::{Collider, Restitution, advance_pair},
    rigid_bodies::RigidBodyState,
};

use super::playback::Playback;

pub(super) type CollisionPlayback = Playback<Collision>;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Participant {
    First,
    Second,
}

impl Participant {
    pub(super) const ALL: [Self; 2] = [Self::First, Self::Second];
}

#[derive(Clone)]
pub(super) struct Collision {
    bodies: [RigidBodyState; 2],
    colliders: [Collider; 2],
    restitution: Restitution,
}

impl Collision {
    pub(super) fn new(
        bodies: [RigidBodyState; 2],
        colliders: [Collider; 2],
        restitution: Restitution,
    ) -> Self {
        Self {
            bodies,
            colliders,
            restitution,
        }
    }

    pub(super) fn position_metres(&self, participant: Participant) -> DVec3 {
        self.bodies[participant as usize].motion().position_metres()
    }

    #[cfg(test)]
    pub(super) fn bodies(&self) -> [RigidBodyState; 2] {
        self.bodies
    }

    pub(super) fn advance(&mut self, interval: StepInterval) {
        let [first, second] = self.bodies;
        // TODO: remove Clone, Copy for understanding
        let [first_collider, second_collider] = &self.colliders;
        let result = advance_pair(
            first,
            first_collider,
            second,
            second_collider,
            self.restitution,
            interval,
        )
        .expect("authored sandbox collision must remain in the translation model's domain");

        self.bodies = [result.first, result.second];
    }
}
