use std::ops::Neg;

use super::OutgoingEdge;
use crate::coord::Coord;
use crate::direction::Direction;

#[derive(Debug, Clone, Copy)]
pub struct IncomingEdge {
    pub dir: Direction,
    pub offset: usize,
}

impl Neg for IncomingEdge {
    type Output = OutgoingEdge;
    fn neg(self) -> Self::Output {
        OutgoingEdge {
            dir: -self.dir,
            offset: self.offset,
        }
    }
}

impl IncomingEdge {
    pub fn new(dir: Direction, offset: usize) -> Self {
        Self { dir, offset }
    }

    pub fn as_coord(&self, size: usize) -> Coord {
        match self.dir {
            Direction::North => Coord {
                x: self.offset,
                y: 0,
            },
            Direction::East => Coord {
                x: size - 1,
                y: self.offset,
            },
            Direction::South => Coord {
                x: self.offset,
                y: size - 1,
            },
            Direction::West => Coord {
                x: 0,
                y: self.offset,
            },
        }
    }
}
