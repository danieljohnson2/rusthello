use std::fmt;

/// Lists the states a cell on the board can be in.
#[derive(Copy, Clone, PartialEq, Eq, Hash)]
pub enum Cell {
    White,
    Black,
}

impl Cell {
    /// Returns the text to display for a cell
    pub fn to_str(self) -> &'static str {
        match self {
            Cell::White => "○",
            Cell::Black => "●",
        }
    }
}

impl fmt::Display for Cell {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.to_str())
    }
}

impl Cell {
    pub fn flipped(self) -> Cell {
        match self {
            Cell::Black => Cell::White,
            Cell::White => Cell::Black,
        }
    }
}
