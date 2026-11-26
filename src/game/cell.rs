use std::fmt;

/// Lists the states a cell on the board can be in.
#[derive(Copy, Clone, PartialEq, Eq, Hash, Debug)]
pub enum Cell {
    White,
    Black,
}

impl Cell {
    /// Returns the text to display for a cell
    pub fn as_str(self) -> &'static str {
        match self {
            Cell::White => "○",
            Cell::Black => "●",
        }
    }

    pub fn flipped(self) -> Cell {
        match self {
            Cell::Black => Cell::White,
            Cell::White => Cell::Black,
        }
    }
}

impl fmt::Display for Cell {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}
