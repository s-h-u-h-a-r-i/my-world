use macroquad::prelude::*;

use super::{BoardView, ENTITY_RADIUS};
use crate::world::{EntityId, Position, World};

pub fn draw(world: &World, view: &BoardView, selected: Option<EntityId>) {
    clear_background(DARKGRAY);

    let board = world.board();
    let (left, top) = view.to_screen(Position { x: 0.0, y: 0.0 });
    let grass = Color::from_rgba(84, 135, 76, 255);
    draw_rectangle(left, top, board.width, board.height, grass);

    for (id, position) in world.placed_entities() {
        let (x, y) = view.to_screen(position);
        let color = if selected == Some(id) { YELLOW } else { WHITE };
        draw_circle(x, y, ENTITY_RADIUS, color);
    }

    if let Some(id) = selected {
        if let Some(position) = world.position(id) {
            let label = format!("{id:?} ({}. {})", position.x, position.y);
            draw_text(&label, 16.0, 28.0, 24.0, WHITE);
        }
    }
}
