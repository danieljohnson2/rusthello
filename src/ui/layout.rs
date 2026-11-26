use crate::game::{Board, Loc};
use macroquad::prelude::*;

/// Where the board appears on screen: the largest square that fits in
/// `area`, centered in it and divided into `width` by `height` cells.
///
/// This stores only the inputs; everything else is computed from them
/// on demand. Since any combination of inputs is a valid layout, the
/// fields are public. It holds plain numbers rather than a borrow of the
/// board, so it is cheap to rebuild each frame and can be kept around
/// while the game is being changed.
#[derive(Copy, Clone, Debug)]
pub struct Layout {
    pub area: Rect,
    pub width: usize,
    pub height: usize,
}

impl Layout {
    /// Lays out `board` within `area`.
    pub fn new(board: &Board, area: Rect) -> Layout {
        Layout {
            area,
            width: board.width(),
            height: board.height(),
        }
    }

    /// The width (and height) of one cell, in pixels. This is rounded down
    /// to whole pixels so grid lines stay crisp.
    pub fn cell_size(&self) -> f32 {
        let cells = self.width.max(self.height) as f32;
        (self.area.w.min(self.area.h) / cells).floor()
    }

    /// The screen rectangle the whole board occupies.
    pub fn square(&self) -> Rect {
        let cell_size = self.cell_size();
        let w = cell_size * self.width as f32;
        let h = cell_size * self.height as f32;
        Rect::new(
            self.area.x + ((self.area.w - w) / 2.0).floor(),
            self.area.y + ((self.area.h - h) / 2.0).floor(),
            w,
            h,
        )
    }

    /// The screen rectangle of one cell.
    pub fn cell_rect(&self, loc: Loc) -> Rect {
        let square = self.square();
        let cell_size = self.cell_size();
        Rect::new(
            square.x + loc.x as f32 * cell_size,
            square.y + loc.y as f32 * cell_size,
            cell_size,
            cell_size,
        )
    }

    /// The cell under a screen position, if there is one.
    pub fn loc_at(&self, pos: Vec2) -> Option<Loc> {
        let square = self.square();
        if !square.contains(pos) {
            return None;
        }
        let cell_size = self.cell_size();
        let x = ((pos.x - square.x) / cell_size) as usize;
        let y = ((pos.y - square.y) / cell_size) as usize;
        // `contains` includes the far edges, which would give x == width.
        (x < self.width && y < self.height).then_some(Loc::new(x, y))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn layout() -> Layout {
        // A wide area, so the board is centered horizontally.
        Layout::new(&Board::new(8, 8), Rect::new(10.0, 20.0, 1000.0, 400.0))
    }

    #[test]
    fn board_is_square_and_centered() {
        let l = layout();
        assert_eq!(l.cell_size(), 50.0);
        assert_eq!(l.square(), Rect::new(310.0, 20.0, 400.0, 400.0));
    }

    #[test]
    fn loc_at_finds_the_cell_under_its_center() {
        let l = layout();
        for (x, y) in [(0, 0), (7, 0), (3, 5), (7, 7)] {
            let loc = Loc::new(x, y);
            assert!(l.loc_at(l.cell_rect(loc).center()) == Some(loc));
        }
    }

    #[test]
    fn loc_at_is_none_outside_the_board() {
        let l = layout();
        assert!(l.loc_at(vec2(0.0, 0.0)).is_none());
        assert!(l.loc_at(vec2(709.0, 419.0)).is_some());
        assert!(l.loc_at(vec2(710.0, 420.0)).is_none()); // far corner
    }
}
