use std::fmt::{Debug, Display};

use crate::direction::Direction;

#[derive(Default, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Coord {
    pub x: usize,
    pub y: usize,
}

impl Debug for Coord {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "({}, {})", self.x, self.y)
    }
}

impl Display for Coord {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        Debug::fmt(self, f)
    }
}

impl Coord {
    pub fn n(&self) -> Self {
        Self {
            x: self.x,
            y: self.y - 1,
        }
    }

    pub fn ne(&self) -> Self {
        Self {
            x: self.x + 1,
            y: self.y - 1,
        }
    }

    pub fn e(&self) -> Self {
        Self {
            x: self.x + 1,
            y: self.y,
        }
    }

    pub fn se(&self) -> Self {
        Self {
            x: self.x + 1,
            y: self.y + 1,
        }
    }

    pub fn s(&self) -> Self {
        Self {
            x: self.x,
            y: self.y + 1,
        }
    }

    pub fn sw(&self) -> Self {
        Self {
            x: self.x - 1,
            y: self.y + 1,
        }
    }

    pub fn w(&self) -> Self {
        Self {
            x: self.x - 1,
            y: self.y,
        }
    }

    pub fn nw(&self) -> Self {
        Self {
            x: self.x - 1,
            y: self.y - 1,
        }
    }

    pub fn direction(&self, dir: Direction) -> Self {
        match dir {
            Direction::North => self.n(),
            Direction::East => self.e(),
            Direction::South => self.s(),
            Direction::West => self.w(),
            Direction::NorthEast => self.ne(),
            Direction::NorthWest => self.nw(),
            Direction::SouthEast => self.se(),
            Direction::SouthWest => self.sw(),
        }
    }

    #[allow(clippy::if_same_then_else)]
    pub fn checked_direction(&self, dir: Direction, max: usize) -> Option<Self> {
        use Direction::*;
        if self.x == 0 && (dir == West || dir == SouthWest || dir == NorthWest) {
            return None;
        } else if self.x >= max && (dir == East || dir == SouthEast || dir == NorthEast) {
            return None;
        }
        if self.y == 0 && (dir == North || dir == NorthEast || dir == NorthWest) {
            return None;
        } else if self.y >= max && (dir == South || dir == SouthEast || dir == SouthWest) {
            return None;
        }

        Some(self.direction(dir))
    }
}
