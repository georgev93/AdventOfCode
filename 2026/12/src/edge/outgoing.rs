use std::ops::Neg;

use super::Edge;
use super::incoming::InteriorEdge;
use crate::coord::Coord;
use crate::direction::Direction;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ExteriorEdge {
    pub dir: Direction,
}

impl Edge for ExteriorEdge {
    fn as_coord(&self, max: usize) -> Coord {
        let interior_edge = &-*self;
        interior_edge.as_coord(max)
    }
}

impl Neg for ExteriorEdge {
    type Output = InteriorEdge;
    fn neg(self) -> Self::Output {
        InteriorEdge { dir: -self.dir }
    }
}

impl From<Direction> for ExteriorEdge {
    fn from(dir: Direction) -> Self {
        Self { dir }
    }
}

impl From<&Direction> for ExteriorEdge {
    fn from(value: &Direction) -> Self {
        Self::from(value.to_owned())
    }
}

impl From<ExteriorEdge> for Direction {
    fn from(value: ExteriorEdge) -> Self {
        value.dir
    }
}

impl From<&ExteriorEdge> for Direction {
    fn from(value: &ExteriorEdge) -> Self {
        Self::from(value.to_owned())
    }
}

impl From<InteriorEdge> for ExteriorEdge {
    fn from(value: InteriorEdge) -> Self {
        -value
    }
}
