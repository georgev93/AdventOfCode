use super::Tile;
use crate::direction::Direction;

#[derive(Debug)]
pub struct OctoTile {}

impl Tile for OctoTile {
    fn get_name(&self) -> char {
        '#'
    }

    fn move_cost(&self, input: &Direction, output: &Direction) -> Option<usize> {
        None
    }
}
