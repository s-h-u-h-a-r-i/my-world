mod board;
mod entity;

use std::collections::{BTreeMap, BTreeSet};

pub use board::{Board, Position};
pub use entity::EntityId;

#[derive(Debug, PartialEq, Eq)]
pub enum PlacementError {
    UnknownEntity,
    OutsideBoard,
}

pub struct World {
    board: Board,
    next_id: u64,
    entities: BTreeSet<EntityId>,
    positions: BTreeMap<EntityId, Position>,
}

impl World {
    pub fn new(board: Board) -> Self {
        Self {
            board,
            next_id: 1,
            entities: BTreeSet::new(),
            positions: BTreeMap::new(),
        }
    }

    pub fn spawn(&mut self) -> EntityId {
        let id = EntityId(self.next_id);
        self.next_id += 1;
        self.entities.insert(id);
        id
    }

    pub fn contains(&self, id: EntityId) -> bool {
        self.entities.contains(&id)
    }

    pub fn board(&self) -> &Board {
        &self.board
    }

    pub fn place(&mut self, id: EntityId, position: Position) -> Result<(), PlacementError> {
        if !self.contains(id) {
            return Err(PlacementError::UnknownEntity);
        }

        if !self.board.contains(position) {
            return Err(PlacementError::OutsideBoard);
        }

        self.positions.insert(id, position);
        Ok(())
    }

    pub fn position(&self, id: EntityId) -> Option<Position> {
        self.positions.get(&id).copied()
    }

    pub fn placed_entities(&self) -> impl DoubleEndedIterator<Item = (EntityId, Position)> + '_ {
        self.positions.iter().map(|(&id, &position)| (id, position))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_entity_exists_before_it_has_a_position() {
        let mut world = World::new(Board {
            width: 640.0,
            height: 360.0,
        });
        let id = world.spawn();

        assert!(world.contains(id));
        assert_eq!(world.position(id), None);
        assert_eq!(world.placed_entities().count(), 0);

        let position = Position { x: 100.0, y: 80.0 };
        world.place(id, position).unwrap();

        assert_eq!(world.position(id), Some(position));
        assert_eq!(
            world.placed_entities().collect::<Vec<_>>(),
            vec![(id, position)]
        );
    }
}
