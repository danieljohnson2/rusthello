use std::collections::VecDeque;

use super::*;
use crate::iterext::*;

/// A valid move: the cell changes needed to execute it. The first change
/// places the new piece; the rest are the pieces it flips. There is always
/// at least one flip, since `Movement::new` refuses to build invalid moves.
#[derive(Clone)]
pub struct Movement {
    flips: Vec<CellChange>,
}

impl Movement {
    /// Constructs a movement for a location on the board. Returns None if
    /// the move is invalid: the location is not empty or would flip no
    /// other cells.
    pub fn new(board: &Board, loc: Loc, cell: Cell) -> Option<Movement> {
        if board[loc].is_some() {
            return None;
        }

        let mut flips: Vec<_> = Movement::find_flippable_around(board, loc, cell)
            .map(|loc| CellChange::new(cell, loc))
            .collect();
        if flips.is_empty() {
            return None;
        }

        flips.insert(0, CellChange::new(cell, loc));
        Some(Movement { flips })
    }

    /// Consumes the movement, giving back its changes in the order they
    /// should be applied. This reuses the Vec's buffer rather than copying it.
    pub fn into_changes(self) -> VecDeque<CellChange> {
        VecDeque::from(self.flips)
    }

    /// Returns a score for this move; moves with higher scores
    /// are preferred.
    pub fn get_score(&self, board: &Board) -> usize {
        let mut score = self.flips.len() + 100; // stay positive
        let loc = self.flips[0].loc;
        let x_edge = loc.x == 0 || loc.x == board.get_width() - 1;
        let y_edge = loc.y == 0 || loc.y == board.get_height() - 1;

        if x_edge && y_edge {
            score += 100 // prefer corners
        } else if x_edge || y_edge {
            score -= 100 // avoid edges
        }

        score
    }

    /// Returns an iterator over all locations on the board that would be flipped
    /// by placing 'cell' and 'start'. If the location indicated is not empty
    /// this returns an empty vector.
    fn find_flippable_around(
        board: &Board,
        start: Loc,
        cell: Cell,
    ) -> impl Iterator<Item = Loc> + '_ {
        const OFFSETS: [(isize, isize); 8] = [
            (-1, -1),
            (-1, 0),
            (-1, 1),
            (0, -1),
            (0, 1),
            (1, -1),
            (1, 0),
            (1, 1),
        ];

        let offsets: &[(isize, isize)] = match board[start] {
            Some(_) => &[(0isize, 0isize); 0],
            None => &OFFSETS,
        };

        offsets.iter().flat_map(move |&(dx, dy)| {
            let candidates = board.cells_from(start, dx, dy).skip(1);
            Movement::find_flippable(board, cell, candidates)
        })
    }

    /// Finds all cells containing opposed cells to 'cell' starting after
    /// 'start' (not including 'start'!) and running until a location matching
    /// 'cell' is found. If no location matching 'cell' is found, this returns an
    /// empty vector.
    fn find_flippable(
        board: &Board,
        cell: Cell,
        candidates: impl Iterator<Item = Loc>,
    ) -> Vec<Loc> {
        let mut buffer: Vec<Loc> = candidates
            .take_while(|&c| board[c].is_some())
            .take_up_to(|&c| board[c] == Some(cell))
            .collect();

        if let Some(&last) = buffer.last()
            && board[last] == Some(cell)
        {
            buffer.pop();
        } else {
            buffer.clear();
        }

        buffer
    }
}

/// This contains a cell to write into a location
/// and the location to put it.
#[derive(Copy, Clone, PartialEq, Eq)]
pub struct CellChange {
    pub cell: Cell,
    pub loc: Loc,
}

impl CellChange {
    pub fn new(cell: Cell, loc: Loc) -> CellChange {
        CellChange { cell, loc }
    }
}
