use super::Tile;
use crate::direction::Direction;

#[derive(Debug)]
pub struct DotTile {}

impl Tile for DotTile {
    fn get_name(&self) -> char {
        '#'
    }

    fn move_cost(&self, input: &Direction, output: &Direction) -> Option<usize> {
        if input == output { None } else { Some(1) }
        // use Direction::*;
        // match (input, output) {
        //     (a, b) if a == b => None,
        //     (North, East) | (East, North) => Some(1),
        //     (North, South) | (South, North) => Some(1),
        //     (North, West) | (West, North) => Some(1),
        //     (East, South) | (South, East) => Some(1),
        //     (East, West) | (West, East) => Some(1),
        //     (South, West) | (West, South) => Some(1),
        // }
    }
}
