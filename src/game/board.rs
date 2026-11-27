use std::cmp::Reverse;
use std::collections::HashMap;
use std::iter;
use std::ops::Index;

use super::{Cell, CellChange, Movement};

/// The grid of cells; essentially a two dimensional array, but it also
/// caches the cell counts used for scoring. Whose turn it is, and whether
/// the game is over, are up to `Game`.
#[derive(Debug)]
pub struct Board {
    width: usize,
    height: usize,
    cells: Vec<Option<Cell>>,
    cell_counts: HashMap<Cell, usize>,
}

impl Board {
    /// Creates a new board with the usual pattern of initial
    /// cells- mostly empty.
    pub fn new(width: usize, height: usize) -> Board {
        use Cell::{Black, White};

        let cells = vec![None; width * height];

        let mut board = Board {
            width,
            height,
            cells,
            cell_counts: HashMap::new(),
        };

        let center = board.center();
        *board.cell_at_mut(Loc::new(center.x, center.y)) = Some(White);
        *board.cell_at_mut(Loc::new(center.x - 1, center.y - 1)) = Some(White);
        *board.cell_at_mut(Loc::new(center.x, center.y - 1)) = Some(Black);
        *board.cell_at_mut(Loc::new(center.x - 1, center.y)) = Some(Black);

        board.update_board_info();

        board
    }

    /// The width of the board.
    pub fn width(&self) -> usize {
        self.width
    }

    /// The height of the board.
    pub fn height(&self) -> usize {
        self.height
    }

    // The center location in the board
    pub fn center(&self) -> Loc {
        Loc::new(self.width / 2, self.height / 2)
    }

    /// This adds a delta to a location, and returns the new location so long as
    /// it is in the board; if not it returns None.
    pub fn offset_within(&self, loc: Loc, dx: isize, dy: isize) -> Option<Loc> {
        loc.offset_within(dx, dy, self.width, self.height)
    }

    /// Returns an iterator over all the locations that are in the board.
    pub fn locations(&self) -> impl Iterator<Item = Loc> {
        let width = self.width();
        let height = self.height();
        (0..height).flat_map(move |y| (0..width).map(move |x| Loc::new(x, y)))
    }

    /// This counts the number of board cells whose value is 'cell'.
    pub fn count_cells(&self, cell: Cell) -> usize {
        *self.cell_counts.get(&cell).unwrap_or(&0)
    }

    /// Returns all valid locations where a given cell can be placed.
    /// They are ordered so the one with the most flips is first; the
    /// AI chooses this move.
    pub fn find_valid_moves(&self, cell: Cell) -> Vec<Movement> {
        let mut valid: Vec<_> = self
            .locations()
            .filter_map(|loc| Movement::new(self, loc, cell))
            .collect();
        valid.sort_by_key(|m| Reverse(m.score(self)));
        valid
    }

    /// True if `cell` has at least one valid move. Cheaper than
    /// `find_valid_moves`, as it stops at the first one and doesn't sort.
    pub fn has_valid_move(&self, cell: Cell) -> bool {
        self.locations()
            .any(|loc| Movement::new(self, loc, cell).is_some())
    }

    /// Decides who moves after `mover` has finished a move: their opponent
    /// if they can move; if not, the opponent forfeits and `mover` goes
    /// again; and if neither can move, nobody does, and the game is over.
    pub fn next_player(&self, mover: Cell) -> Option<Cell> {
        [mover.flipped(), mover]
            .into_iter()
            .find(|&player| self.has_valid_move(player))
    }

    /// Applies a cell change to the board and returns true if any
    /// changes were made. If so, it also updates the board info.
    pub fn apply_change(&mut self, change: CellChange) -> bool {
        let cell = self.cell_at_mut(change.loc);

        if *cell != Some(change.cell) {
            *cell = Some(change.cell);
            self.update_board_info();
            true
        } else {
            false
        }
    }

    // Returns an iterator the gives the locations starting from 'start'
    // and incrementing by (dx, dy). The iterator ends when it runs off the board.
    pub fn cells_from(&self, start: Loc, dx: isize, dy: isize) -> impl Iterator<Item = Loc> {
        iter::successors(Some(start), move |&l| self.offset_within(l, dx, dy))
    }

    /// Returns a mutable borrow of the slot indicated by the location;
    /// if you modify it, call update_board_info() to update the statistics
    /// we keep. You can mutate many cells before the update, though.
    fn cell_at_mut(&mut self, loc: Loc) -> &mut Option<Cell> {
        let idx = loc.y * self.width + loc.x;
        &mut self.cells[idx]
    }

    /// Updates the cached counts of cells to reflect the cell array.
    fn update_board_info(&mut self) {
        let mut cell_counts = HashMap::new();

        for here in self.locations() {
            if let Some(cell) = self[here] {
                let e = cell_counts.entry(cell).or_insert(0);
                *e += 1;
            }
        }

        self.cell_counts = cell_counts;
    }
}

impl Index<Loc> for Board {
    type Output = Option<Cell>;

    fn index(&self, index: Loc) -> &Self::Output {
        let idx = index.y * self.width + index.x;
        &self.cells[idx]
    }
}

/// Represents a position on the board.
#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub struct Loc {
    pub x: usize,
    pub y: usize,
}

impl Loc {
    /// Creates a new Loc with the given co-ordinates.
    pub fn new(x: usize, y: usize) -> Loc {
        Loc { x, y }
    }

    /// This adds a delta to a location, and returns the new location so long as
    /// it is in the indicated rage; if not it returns None. It can have an x
    /// co-ordinate from 0 to width-1, and y can go from 0 to height-1.
    pub fn offset_within(self, dx: isize, dy: isize, width: usize, height: usize) -> Option<Loc> {
        let x = self.x.checked_add_signed(dx)?;
        let y = self.y.checked_add_signed(dy)?;
        (x < width && y < height).then_some(Loc::new(x, y))
    }
}
