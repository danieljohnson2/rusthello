use crate::game::*;
use macroquad::prelude::*;
use std::cmp::*;

const PANEL: Color = Color::new(0.85, 0.85, 0.82, 1.0);
const SHADOW: Color = Color::new(0.0, 0.0, 0.0, 0.35);
const INK: Color = Color::new(0.1, 0.1, 0.1, 1.0);

/// A view to display the score, and when the game is over
/// it declares the winner.
pub struct ScoreboardView {
    game: GameRef,
}

impl ScoreboardView {
    pub fn new(game: GameRef) -> ScoreboardView {
        ScoreboardView { game }
    }

    pub fn draw(&self, area: Rect) {
        let game = self.game.borrow();
        let board = game.to_board();
        let game_over = board.is_game_over();
        let black_score = board.count_cells(Cell::Black);
        let white_score = board.count_cells(Cell::White);

        // Vertically centered in its area, as the old terminal version was.
        let height = if game_over { 190.0 } else { 130.0 };
        let panel = Rect::new(area.x, area.y + (area.h - height) / 2.0, area.w, height);
        draw_rectangle(panel.x + 6.0, panel.y + 6.0, panel.w, panel.h, SHADOW);
        draw_rectangle(panel.x, panel.y, panel.w, panel.h, PANEL);

        let left = panel.x + 24.0;
        score_line(left, panel.y + 40.0, BLACK, black_score);
        score_line(left, panel.y + 95.0, WHITE, white_score);

        if game_over {
            let winner = match black_score.cmp(&white_score) {
                Ordering::Greater => "Black wins",
                Ordering::Less => "White wins",
                Ordering::Equal => "Draw",
            };
            draw_text("GAME OVER", left, panel.y + 145.0, 28.0, INK);
            draw_text(winner, left, panel.y + 175.0, 28.0, INK);
        }

        fn score_line(x: f32, center_y: f32, disc: Color, score: usize) {
            draw_circle(x + 16.0, center_y, 16.0, disc);
            draw_circle_lines(x + 16.0, center_y, 16.0, 1.5, GRAY);
            draw_text(score.to_string(), x + 48.0, center_y + 12.0, 40.0, INK);
        }
    }
}
