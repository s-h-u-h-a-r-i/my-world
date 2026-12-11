use bevy::{math::DVec3, prelude::*};
use simulation::physics::{
    StepInterval,
    contact::{Collider, PairStepError, Restitution, advance_pair},
    rigid_bodies::{LinearMotion, RigidBodyState},
};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Participant {
    First,
    Second,
}

impl Participant {
    pub(super) const ALL: [Self; 2] = [Self::First, Self::Second];
}

/// State shared by the sandbox's fixed-length, translation-only collision demonstrations.
#[derive(Resource)]
pub(super) struct Playback {
    initial_bodies: [RigidBodyState; 2],
    bodies: [RigidBodyState; 2],
    colliders: [Collider; 2],
    restitution: Restitution,
    total_steps: usize,
    remaining_steps: usize,
}

impl Playback {
    pub(super) fn new(
        bodies: [RigidBodyState; 2],
        colliders: [Collider; 2],
        restitution: Restitution,
        total_steps: usize,
    ) -> Self {
        Self {
            initial_bodies: bodies,
            bodies,
            colliders,
            restitution,
            total_steps,
            remaining_steps: total_steps,
        }
    }

    pub(super) fn position_metres(&self, participant: Participant) -> DVec3 {
        self.bodies[participant as usize].motion().position_metres()
    }

    #[cfg(test)]
    pub(super) fn bodies(&self) -> [RigidBodyState; 2] {
        self.bodies
    }

    pub(super) fn is_complete(&self) -> bool {
        self.remaining_steps == 0
    }

    fn step(&mut self, interval: StepInterval) -> Result<(), PairStepError> {
        let [first, second] = self.bodies;
        let [first_collider, second_collider] = &self.colliders;
        let result = advance_pair(
            first,
            first_collider,
            second,
            second_collider,
            self.restitution,
            interval,
        )?;
        self.bodies = [result.first, result.second];
        self.remaining_steps -= 1;
        Ok(())
    }
}

pub(super) fn authored_body(
    mass_kg: f64,
    position_metres: DVec3,
    velocity_metres_per_second: DVec3,
) -> RigidBodyState {
    let motion = LinearMotion::new(position_metres, velocity_metres_per_second)
        .expect("sandbox scenario must supply finite initial motion");
    RigidBodyState::new(mass_kg, motion)
        .expect("sandbox scenario must supply a positive finite mass")
}

pub(super) fn advance(mut playback: ResMut<Playback>, time: Res<Time<Fixed>>) {
    if !playback.is_complete() {
        playback
            .step(StepInterval::from(time.delta()))
            .expect("authored sandbox collision must remain in the translation model's domain");
    }
}

pub(super) fn replay(mut playback: ResMut<Playback>) {
    playback.bodies = playback.initial_bodies;
    playback.remaining_steps = playback.total_steps;
}
