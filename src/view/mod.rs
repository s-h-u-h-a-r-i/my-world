pub mod render;

use crate::world::{Board, EntityId, Position, World};

pub const ENTITY_RADIUS: f32 = 12.0;

pub struct BoardView {
    left: f32,
    top: f32,
}

impl BoardView {
    pub fn centered(board: &Board, screen_width: f32, screen_height: f32) -> Self {
        Self {
            left: (screen_width - board.width) / 2.0,
            top: (screen_height - board.height) / 2.0,
        }
    }

    pub fn to_screen(&self, position: Position) -> (f32, f32) {
        (self.left + position.x, self.top + position.y)
    }

    pub fn pick(&self, world: &World, screen_x: f32, screen_y: f32) -> Option<EntityId> {
        let click = Position {
            x: screen_x - self.left,
            y: screen_y - self.top,
        };

        if !world.board().contains(click) {
            return None;
        }

        world.placed_entities().rev().find_map(|(id, position)| {
            let dx = click.x - position.x;
            let dy = click.y - position.y;
            (dx * dx + dy * dy <= ENTITY_RADIUS * ENTITY_RADIUS).then_some(id)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_same_entity_can_be_selected_after_resizing() {
        let mut world = World::new(Board {
            width: 640.0,
            height: 360.0,
        });
        let id = world.spawn();
        world.place(id, Position { x: 100.0, y: 80.0 }).unwrap();

        let small = BoardView::centered(world.board(), 800.0, 600.0);
        assert_eq!(small.pick(&world, 180.0, 200.0), Some(id));

        let large = BoardView::centered(world.board(), 1000.0, 800.0);
        assert_eq!(large.pick(&world, 280.0, 300.0), Some(id));
        assert_eq!(large.pick(&world, 350.0, 300.0), None)
    }
}
