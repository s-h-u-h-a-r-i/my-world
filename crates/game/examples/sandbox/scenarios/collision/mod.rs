pub(super) mod view;

use bevy::math::DVec3;
use bevy::prelude::{ContextExt, Result};
use simulation::physics::{
    StepInterval,
    contact::{Collider, Restitution, advance_pair},
    rigid_bodies::RigidBodyState,
};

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

    pub(super) fn advance(&self, interval: StepInterval) -> Result<Self> {
        let [first, second] = self.bodies;
        let [first_collider, second_collider] = &self.colliders;
        let result = advance_pair(
            first,
            first_collider,
            second,
            second_collider,
            self.restitution,
            interval,
        )
        .context("could not advance the collision")?;

        Ok(Self {
            bodies: [result.first, result.second],
            ..self.clone()
        })
    }
}
