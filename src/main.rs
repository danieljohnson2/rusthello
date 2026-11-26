use macroquad::prelude::*;

mod game;
mod iterext;
mod ui;

use crate::game::{Board, Game};
use crate::ui::{BoardView, ScoreboardView};

const BACKGROUND: Color = Color::new(0.08, 0.12, 0.3, 1.0);
const MARGIN: f32 = 24.0;
const SCOREBOARD_WIDTH: f32 = 220.0;

fn window_conf() -> Conf {
    Conf {
        window_title: "Rusthello".to_owned(),
        window_width: 900,
        window_height: 640,
        ..Default::default()
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    let board = Board::new(8, 8);
    let mut boardview = BoardView::new(&board);
    let mut game = Game::new(board);
    let scoreboard = ScoreboardView::new();

    loop {
        if is_key_pressed(KeyCode::Q) || is_key_pressed(KeyCode::Escape) {
            break;
        }

        // The board takes whatever space the scoreboard leaves, so the
        // window can be resized freely.
        let board_area = Rect::new(
            MARGIN,
            MARGIN,
            screen_width() - SCOREBOARD_WIDTH - MARGIN * 3.0,
            screen_height() - MARGIN * 2.0,
        );
        let score_area = Rect::new(
            board_area.right() + MARGIN,
            MARGIN,
            SCOREBOARD_WIDTH,
            board_area.h,
        );

        game.update();
        if let Some(loc) = boardview.update(game.board(), board_area) {
            game.play_human_move(loc);
        }

        clear_background(BACKGROUND);

        let board = game.board();
        boardview.draw(board, board_area);
        scoreboard.draw(board, score_area);

        next_frame().await
    }
}
