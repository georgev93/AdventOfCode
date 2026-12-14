use std::ops::Neg;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Direction {
    North,
    NorthEast,
    East,
    SouthEast,
    South,
    SouthWest,
    West,
    NorthWest,
}

impl Neg for Direction {
    type Output = Self;
    fn neg(self) -> Self::Output {
        match self {
            Self::North => Self::South,
            Self::East => Self::West,
            Self::South => Self::North,
            Self::West => Self::East,
            Self::NorthEast => Self::SouthWest,
            Self::NorthWest => Self::SouthEast,
            Self::SouthEast => Self::NorthWest,
            Self::SouthWest => Self::NorthEast,
        }
    }
}

impl Direction {
    pub fn options(c: &char) -> Vec<Direction> {
        match c {
            '.' => vec![Self::North, Self::East, Self::South, Self::West],
            '#' => vec![],
            '|' => vec![Self::North, Self::South],
            '-' => vec![Self::East, Self::West],
            'L' => vec![Self::North, Self::East],
            'J' => vec![Self::North, Self::West],
            'F' => vec![Self::East, Self::South],
            '7' => vec![Self::South, Self::West],
            other => panic!("Cannot get directions from character {other}"),
        }
    }
}
