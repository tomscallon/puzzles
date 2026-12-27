use std::collections::HashMap;
use std::fmt::Debug;

#[derive(PartialEq, Eq, Hash)]
pub struct Position(u8, u8);

impl Debug for Position {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("Position").field(&self.0).field(&self.1).finish()
    }
}

impl From<(u8, u8)> for Position {
  fn from((row, col): (u8, u8)) -> Position {
    Position(row, col)
  }
}

pub struct Puzzle {
  rows: u8,
  cols: u8,
  islands: HashMap<Position, u8>,
}

impl Puzzle {
  pub fn new<P: Into<Position>>(rows: u8, cols: u8, islands: HashMap<P, u8>) -> Puzzle {
    Puzzle {
      rows,
      cols,
      islands: islands.into_iter().map(|(p, s)| (p.into(), s)).collect(),
    }
  }
}

impl Debug for Puzzle {
  fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    f.debug_struct("Puzzle")
      .field("rows", &self.rows)
      .field("cols", &self.cols)
      .field("islands", &self.islands)
      .finish()
  }
}
