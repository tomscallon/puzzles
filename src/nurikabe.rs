use std::fmt::Debug;

pub struct Position {
  row: u8,
  col: u8,
}

impl Position {
  pub fn new(row: u8, col: u8) -> Position {
    Position { row, col }
  }
}

pub struct Puzzle {
  rows: u8,
  cols: u8,
  islands: Vec<Position>,
}

impl Puzzle {
  pub fn new(rows: u8, cols: u8, islands: Vec<Position>) -> Puzzle {
    Puzzle {
      rows,
      cols,
      islands,
    }
  }
}

impl Debug for Puzzle {
  fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    f.debug_struct("Puzzle")
      .field("rows", &self.rows)
      .field("cols", &self.cols)
      .field("islands", &self.islands.len())
      .finish()
  }
}
