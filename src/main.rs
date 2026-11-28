use macroquad::prelude::*;

#[macroquad::main("My World")]
async fn main() {
    let board_width = 640.0;
    let board_height = 360.0;
    let grass = Color::from_rgba(84, 135, 76, 255);

    loop {
        clear_background(DARKGRAY);

        let board_left = (screen_width() - board_width) / 2.0;
        let board_top = (screen_height() - board_height) / 2.0;

        draw_rectangle(board_left, board_top, board_width, board_height, grass);

        next_frame().await;
    }
}