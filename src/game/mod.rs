use std::collections::VecDeque;
use std::time::{Duration, Instant};

mod board;
mod cell;
mod movement;

pub use board::{Board, Loc};
pub use cell::Cell;
pub use movement::{CellChange, Movement};

/// Game holds onto the board and all game state; it knows
/// who gets the next move, and tracks on-going moves as they
/// happen.
#[derive(Debug)]
pub struct Game {
    board: Board,
    next_move: Cell,
    /// Changes from the current move that have yet to be applied;
    /// empty when no move is being played out.
    pending: VecDeque<CellChange>,
    next_move_time: Instant,
}

impl Game {
    /// The colour the human plays.
    pub const HUMAN: Cell = Cell::Black;
    /// The colour the computer plays.
    pub const AI: Cell = Cell::White;

    pub fn new(board: Board) -> Game {
        let start = Instant::now();

        Game {
            board,
            next_move: Cell::Black,
            pending: VecDeque::new(),
            next_move_time: start,
        }
    }

    /// Provides an immutable reference to the board.
    pub fn board(&self) -> &Board {
        &self.board
    }

    /// Advances the game; call this once per frame. It plays out any
    /// pending changes that are due, and starts the AI's move when it
    /// is the AI's turn.
    pub fn update(&mut self) {
        if self.check_move() == Some(Game::AI)
            && let Some(mv) = self.ai_movement()
        {
            self.begin_movement(mv);
        }
    }

    /// Plays the human's move at `loc`. This does nothing and returns
    /// false if it is not the human's turn, or if `loc` is not a valid move.
    pub fn play_human_move(&mut self, loc: Loc) -> bool {
        if self.check_move() == Some(Game::HUMAN)
            && let Some(mv) = self.player_movement(loc)
        {
            self.begin_immediate_movement(mv)
        } else {
            false
        }
    }

    /// Checks the game state and returns the cell of the player
    /// whose move it now is. This will also apply pending changes, so it
    /// can change the game state. If any changes are still pending
    /// when it returns, it returns None- nobody can move until they clear.
    ///
    /// Pending changes run on a timer; this may do nothing (and return None)
    /// if there are pending changes that are not yet due.
    fn check_move(&mut self) -> Option<Cell> {
        let now = Instant::now();
        while now >= self.next_move_time {
            let Some(change) = self.pending.pop_front() else {
                break;
            };
            self.next_move_time += Duration::from_millis(100);
            self.board.apply_change(change);

            if self.pending.is_empty() {
                // That was the last change; hand the turn over, unless
                // the other player has no valid moves.
                let f = self.next_move.flipped();
                if !self.board.find_valid_moves(f).is_empty() {
                    self.next_move = f;
                }
            }
        }

        // While a move is being played out, it is nobody's turn.
        self.pending.is_empty().then_some(self.next_move)
    }

    /// Constructs a movement for the current player at the location
    /// indicated. Returns None if that is not a valid move.
    fn player_movement(&self, loc: Loc) -> Option<Movement> {
        Movement::new(&self.board, loc, self.next_move)
    }

    /// Picks the AI's preferred movement for the current player.
    /// Returns None if the current player has no valid moves.
    fn ai_movement(&self) -> Option<Movement> {
        self.board
            .find_valid_moves(self.next_move)
            .into_iter()
            .next()
    }

    /// This plays a move. The move will play out over time, and
    /// it will switch to a new player's turn only when complete.
    ///
    /// This returns false if another movement is still being played out;
    /// in this case no new movement is begun.
    fn begin_movement(&mut self, mv: Movement) -> bool {
        if !self.pending.is_empty() {
            return false;
        }
        self.pending = mv.into_changes();
        true
    }

    /// This plays a move, like begin_movement. This will also speed the move
    /// up slightly so the first flip will occur at once.
    fn begin_immediate_movement(&mut self, mv: Movement) -> bool {
        if self.begin_movement(mv) {
            self.next_move_time = Instant::now();
            self.check_move();
            true
        } else {
            false
        }
    }
}
