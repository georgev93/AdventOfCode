use std::ops::Neg;

use super::Edge;
use super::ExteriorEdge;
use crate::coord::Coord;
use crate::direction::Direction;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InteriorEdge {
    pub dir: Direction,
}

impl Edge for InteriorEdge {
    fn as_coord(&self, size: usize) -> Coord {
        let midpoint = size / 2;
        match self.dir {
            Direction::North => Coord { x: midpoint, y: 0 },
            Direction::East => Coord {
                x: size - 1,
                y: midpoint,
            },
            Direction::South => Coord {
                x: midpoint,
                y: size - 1,
            },
            Direction::West => Coord { x: 0, y: midpoint },
        }
    }
}

impl Neg for InteriorEdge {
    type Output = ExteriorEdge;
    fn neg(self) -> Self::Output {
        ExteriorEdge { dir: -self.dir }
    }
}

impl From<Direction> for InteriorEdge {
    fn from(dir: Direction) -> Self {
        Self { dir }
    }
}

impl From<&Direction> for InteriorEdge {
    fn from(value: &Direction) -> Self {
        Self::from(value.to_owned())
    }
}

impl From<InteriorEdge> for Direction {
    fn from(value: InteriorEdge) -> Self {
        value.dir
    }
}

impl From<&InteriorEdge> for Direction {
    fn from(value: &InteriorEdge) -> Self {
        Self::from(value.to_owned())
    }
}

impl From<ExteriorEdge> for InteriorEdge {
    fn from(value: ExteriorEdge) -> Self {
        -value
    }
}
