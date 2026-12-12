use std::ops::Neg;

use super::incoming::IncomingEdge;
use crate::coord::Coord;
use crate::direction::Direction;

#[derive(Debug, Clone, Copy)]
pub struct OutgoingEdge {
    pub dir: Direction,
    pub offset: usize,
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

impl OutgoingEdge {
    pub fn new(dir: Direction, offset: usize) -> Self {
        Self { dir, offset }
    }
}
