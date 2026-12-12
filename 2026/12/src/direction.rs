use std::ops::Neg;

use crate::coord::Coord;

pub const WALK_DIRS: [Direction; 4] = [
    Direction::North,
    Direction::East,
    Direction::South,
    Direction::West,
];

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Direction {
    North,
    East,
    South,
    West,
}

impl From<&Direction> for usize {
    fn from(value: &Direction) -> Self {
        match value {
            Direction::North => 0,
            Direction::East => 1,
            Direction::South => 2,
            Direction::West => 3,
        }
    }
}

impl From<Direction> for usize {
    fn from(value: Direction) -> Self {
        (&value).into()
    }
}

impl From<usize> for Direction {
    fn from(value: usize) -> Self {
        match value {
            0 => Direction::North,
            1 => Direction::East,
            2 => Direction::South,
            3 => Direction::West,
            _ => panic!("Tried to convert weird number to direction"),
        }
    }
}

impl Neg for Direction {
    type Output = Self;
    fn neg(self) -> Self::Output {
        match self {
            Self::North => Self::South,
            Self::East => Self::West,
            Self::South => Self::North,
            Self::West => Self::East,
        }
    }
}

impl Direction {
    pub fn from_diff(old: &Coord, new: &Coord) -> Self {
        let is_north = old.y > new.y;
        let is_south = old.y < new.y;
        let is_west = old.x > new.x;
        let is_east = old.x < new.x;
        match (is_north, is_east, is_south, is_west) {
            (true, false, false, false) => Self::North,
            (false, true, false, false) => Self::East,
            (false, false, true, false) => Self::South,
            (false, false, false, true) => Self::West,
            (false, false, false, false) => panic!("Cant find direction when point is the same"),
            (_, _, _, _) => panic!(
                "Direction not implemented: N - {is_north}, E - {is_east}, S - {is_south}, W - {is_west}"
            ),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn diff() {
        assert_eq!(
            Direction::from_diff(&Coord { x: 1, y: 1 }, &Coord { x: 1, y: 2 }),
            Direction::South
        );

        assert_eq!(
            Direction::from_diff(&Coord { x: 1, y: 1 }, &Coord { x: 1, y: 0 }),
            Direction::North
        );

        assert_eq!(
            Direction::from_diff(&Coord { x: 1, y: 1 }, &Coord { x: 2, y: 1 }),
            Direction::East
        );

        assert_eq!(
            Direction::from_diff(&Coord { x: 1, y: 1 }, &Coord { x: 0, y: 1 }),
            Direction::West
        );
    }
}
