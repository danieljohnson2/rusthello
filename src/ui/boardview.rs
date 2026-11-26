use super::Layout;
use crate::game::*;
use macroquad::prelude::*;

const FELT: Color = Color::new(0.12, 0.43, 0.24, 1.0);
const GRID: Color = Color::new(0.05, 0.22, 0.11, 1.0);
const VALID: Color = Color::new(1.0, 1.0, 1.0, 0.9);
const INVALID: Color = Color::new(0.9, 0.2, 0.2, 0.9);

/// A view to display the board's cells; it also
/// tracks the cursor used by the player to make moves.
pub struct BoardView {
    cursor: Loc,
}

impl BoardView {
    pub fn new(board: &Board) -> BoardView {
        let cursor = board.get_board_center();
        BoardView { cursor }
    }

    /// Advances the game, lets the AI move when it is white's turn, and
    /// handles keyboard and mouse input. `area` is where the board is drawn,
    /// which is needed to work out which cell the mouse is over.
    pub fn update(&mut self, game: &mut Game, area: Rect) {
        {
            if game.check_move() == Some(Cell::White)
                && let Some(mv) = game.get_ai_movement()
            {
                game.begin_movement(mv);
            }
        }

        let board = game.to_board();

        if is_key_pressed(KeyCode::Up) {
            self.move_cursor(0, -1, board);
        }
        if is_key_pressed(KeyCode::Down) {
            self.move_cursor(0, 1, board);
        }
        if is_key_pressed(KeyCode::Left) {
            self.move_cursor(-1, 0, board);
        }
        if is_key_pressed(KeyCode::Right) {
            self.move_cursor(1, 0, board);
        }

        // The mouse only takes over the cursor when it moves, so it doesn't
        // fight with the arrow keys while it sits still over the board.
        let layout = Layout::new(board, area);
        let hovered = layout.loc_at(mouse_position().into());
        if let Some(loc) = hovered {
            if mouse_delta_position() != Vec2::ZERO {
                self.cursor = loc;
            }
            if is_mouse_button_pressed(MouseButton::Left) {
                self.cursor = loc;
                self.make_move(game);
                return; // don't make two moves!
            }
        }

        if is_key_pressed(KeyCode::Space) || is_key_pressed(KeyCode::Enter) {
            self.make_move(game);
        }
    }

    pub fn draw(&self, board: &Board, area: Rect) {
        let layout = Layout::new(board, area);
        let square = layout.square();
        let cell_size = layout.cell_size();

        draw_rectangle(square.x, square.y, square.w, square.h, FELT);

        for x in 0..=board.get_width() {
            let px = square.x + x as f32 * cell_size;
            draw_line(px, square.y, px, square.y + square.h, 2.0, GRID);
        }
        for y in 0..=board.get_height() {
            let py = square.y + y as f32 * cell_size;
            draw_line(square.x, py, square.x + square.w, py, 2.0, GRID);
        }

        for loc in board.locations() {
            let r = layout.cell_rect(loc);
            let center = r.center();
            let radius = r.w * 0.4;
            match board[loc] {
                Some(Cell::Black) => {
                    draw_circle(center.x, center.y, radius, BLACK);
                }
                Some(Cell::White) => {
                    draw_circle(center.x, center.y, radius, WHITE);
                    draw_circle_lines(center.x, center.y, radius, 1.5, GRAY);
                }
                None => {}
            }
        }

        if !board.is_game_over() {
            let candidate_move = Movement::new(board, self.cursor, Cell::Black);
            let color = match candidate_move.is_some() {
                true => VALID,
                false => INVALID,
            };
            let r = layout.cell_rect(self.cursor);
            draw_rectangle_lines(r.x + 2.0, r.y + 2.0, r.w - 4.0, r.h - 4.0, 4.0, color);
        }
    }

    fn move_cursor(&mut self, dx: isize, dy: isize, board: &Board) -> bool {
        if let Some(l) = board.offset_within(self.cursor, dx, dy) {
            self.cursor = l;
            true
        } else {
            false
        }
    }

    fn make_move(&mut self, game: &mut Game) {
        if game.check_move() == Some(Cell::Black)
            && let Some(mv) = game.get_player_movement(self.cursor)
        {
            game.begin_immediate_movement(mv);
        }
    }
}
