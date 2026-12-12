use std::ops::Neg;

use crate::coord::Coord;
use crate::direction::Direction;

#[derive(Debug, Clone, Copy)]
pub struct IncomingEdge {
    pub dir: Direction,
    pub offset: usize,
}

#[derive(Debug, Clone, Copy)]
pub struct OutgoingEdge {
    pub dir: Direction,
    pub offset: usize,
}

#[derive(Debug, Clone)]
pub struct EdgeScores {
    pub dir: Direction,
    pub scores: Vec<Option<usize>>,
}

impl EdgeScores {
    pub fn is_empty(&self) -> bool {
        self.scores.iter().all(|s| s.is_none())
    }
}

impl EdgeScores {
    pub fn new(dir: Direction, scores: Vec<Option<usize>>) -> Self {
        Self { dir, scores }
    }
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

impl Neg for OutgoingEdge {
    type Output = IncomingEdge;
    fn neg(self) -> Self::Output {
        IncomingEdge {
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
