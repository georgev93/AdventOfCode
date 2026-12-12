use std::ops::Neg;

use crate::direction::Direction;

#[derive(Debug, Clone, Copy)]
pub struct IncomingEdge {
    dir: Direction,
    offset: usize,
}

#[derive(Debug, Clone, Copy)]
pub struct OutgoingEdge {
    dir: Direction,
    offset: usize,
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
