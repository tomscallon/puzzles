use std::collections::HashMap;
use std::fmt::{Debug, Display};

use itertools::Itertools;

#[derive(PartialEq, Eq, Hash)]
pub struct Position(u8, u8);

impl Debug for Position {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("Position")
            .field(&self.0)
            .field(&self.1)
            .finish()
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

const OH: char = '━';
const OV: char = '┃';
const OTL: char = '┏';
const OTR: char = '┓';
const OBL: char = '┗';
const OBR: char = '┛';
const OLB: char = '┠';
const ORB: char = '┨';
const OTB: char = '┯';
const OBB: char = '┷';
const IH: char = '─';
const IV: char = '│';
const IX: char = '┼';

impl Display for Puzzle {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let csize: usize = (self.cols - 1).into();
        let oh: String = std::iter::repeat_n(OH, 3).collect();

        let top = format!("{}{}", oh, OTB).repeat(csize);
        write!(f, "{}{}{}{}\n", OTL, top, oh, OTR)?;

        let ih: String = std::iter::repeat_n(IH, 3).collect();
        let inner = format!("{}{}", ih, IX).repeat(csize);
        let inner = format!("{}{}{}{}\n", OLB, inner, ih, ORB);
        for r in 0..self.rows {
            if r > 0 {
                write!(f, "{}", inner)?;
            }

            let content: String = (0..self.cols)
                .map(|c| {
                    self.islands
                        .get(&(r, c).into())
                        .map_or(' ', |x| x.to_string().chars().next().unwrap())
                })
                .intersperse(IV)
                .intersperse(' ')
                .collect();
            write!(f, "{} {} {}\n", OV, content, OV)?;
        }

        let bottom = format!("{}{}", oh, OBB).repeat(csize);
        write!(f, "{}{}{}{}", OBL, bottom, oh, OBR)
    }
}
