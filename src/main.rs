mod view;
mod world;

use macroquad::prelude::*;
use view::{BoardView, render};
use world::{Board, Position, World};

#[macroquad::main("My World")]
async fn main() {
    let mut world = World::new(Board {
        width: 640.0,
        height: 360.0,
    });

    let first = world.spawn();
    world.place(first, Position { x: 140.0, y: 120.0 }).unwrap();

    let second = world.spawn();
    world
        .place(second, Position { x: 410.0, y: 220.0 })
        .unwrap();

    let mut selected = None;

    loop {
        let view = BoardView::centered(world.board(), screen_width(), screen_height());

        if is_mouse_button_pressed(MouseButton::Left) {
            let (x, y) = mouse_position();
            selected = view.pick(&world, x, y);
        }

        render::draw(&world, &view, selected);
        next_frame().await;
    }
}
