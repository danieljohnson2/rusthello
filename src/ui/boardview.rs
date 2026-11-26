use crate::game::*;
use macroquad::prelude::*;

const FELT: Color = Color::new(0.12, 0.43, 0.24, 1.0);
const GRID: Color = Color::new(0.05, 0.22, 0.11, 1.0);
const VALID: Color = Color::new(1.0, 1.0, 1.0, 0.9);
const INVALID: Color = Color::new(0.9, 0.2, 0.2, 0.9);

/// A view to display the board's cells; it also
/// tracks the cursor used by the player to make moves.
pub struct BoardView {
    game: GameRef,
    cursor: Loc,
}

impl BoardView {
    pub fn new(game: GameRef) -> BoardView {
        let cursor = game.borrow().to_board().get_board_center();
        BoardView { game, cursor }
    }

    /// Advances the game, lets the AI move when it is white's turn, and
    /// handles keyboard and mouse input. `area` is where the board is drawn,
    /// which is needed to work out which cell the mouse is over.
    pub fn update(&mut self, area: Rect) {
        {
            let mut game = self.game.borrow_mut();
            if game.check_move() == Some(Cell::White)
                && let Some(mv) = game.get_ai_movement()
            {
                game.begin_movement(mv);
            }
        }

        if is_key_pressed(KeyCode::Up) {
            self.move_cursor(0, -1);
        }
        if is_key_pressed(KeyCode::Down) {
            self.move_cursor(0, 1);
        }
        if is_key_pressed(KeyCode::Left) {
            self.move_cursor(-1, 0);
        }
        if is_key_pressed(KeyCode::Right) {
            self.move_cursor(1, 0);
        }
        if is_key_pressed(KeyCode::Space) || is_key_pressed(KeyCode::Enter) {
            self.make_move();
        }

        // The mouse only takes over the cursor when it moves, so it doesn't
        // fight with the arrow keys while it sits still over the board.
        let hovered = self.loc_at(area, mouse_position().into());
        if let Some(loc) = hovered {
            if mouse_delta_position() != Vec2::ZERO {
                self.cursor = loc;
            }
            if is_mouse_button_pressed(MouseButton::Left) {
                self.cursor = loc;
                self.make_move();
            }
        }
    }

    pub fn draw(&self, area: Rect) {
        let game = self.game.borrow();
        let board = game.to_board();
        let square = Self::board_square(board, area);
        let cell_size = square.w / board.get_width() as f32;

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
            let r = Self::cell_rect(board, area, loc);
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
            let r = Self::cell_rect(board, area, self.cursor);
            draw_rectangle_lines(r.x + 2.0, r.y + 2.0, r.w - 4.0, r.h - 4.0, 4.0, color);
        }
    }

    fn move_cursor(&mut self, dx: isize, dy: isize) -> bool {
        let game = self.game.borrow();
        let board = game.to_board();
        if let Some(l) = board.offset_within(self.cursor, dx, dy) {
            self.cursor = l;
            true
        } else {
            false
        }
    }

    fn make_move(&mut self) {
        let mut game = self.game.borrow_mut();
        if game.check_move() == Some(Cell::Black)
            && let Some(mv) = game.get_player_movement(self.cursor)
        {
            game.begin_immediate_movement(mv);
        }
    }

    /// The largest square that fits in `area`, centered in it; the board
    /// is drawn there.
    fn board_square(board: &Board, area: Rect) -> Rect {
        let cells = board.get_width().max(board.get_height()) as f32;
        let cell_size = (area.w.min(area.h) / cells).floor();
        let w = cell_size * board.get_width() as f32;
        let h = cell_size * board.get_height() as f32;
        Rect::new(
            area.x + ((area.w - w) / 2.0).floor(),
            area.y + ((area.h - h) / 2.0).floor(),
            w,
            h,
        )
    }

    /// The screen rectangle of one cell.
    fn cell_rect(board: &Board, area: Rect, loc: Loc) -> Rect {
        let square = Self::board_square(board, area);
        let cell_size = square.w / board.get_width() as f32;
        Rect::new(
            square.x + loc.x as f32 * cell_size,
            square.y + loc.y as f32 * cell_size,
            cell_size,
            cell_size,
        )
    }

    /// The cell under a screen position, if there is one.
    fn loc_at(&self, area: Rect, pos: Vec2) -> Option<Loc> {
        let game = self.game.borrow();
        let board = game.to_board();
        let square = Self::board_square(board, area);
        if !square.contains(pos) {
            return None;
        }
        let cell_size = square.w / board.get_width() as f32;
        let x = ((pos.x - square.x) / cell_size) as usize;
        let y = ((pos.y - square.y) / cell_size) as usize;
        if x < board.get_width() && y < board.get_height() {
            Some(Loc::new(x, y))
        } else {
            None
        }
    }
}
