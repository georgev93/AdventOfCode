mod dot;
mod octo;

use std::fmt::Debug;

use crate::direction::Direction;

use super::grid::Room;

pub trait Tile: Debug {
    fn move_cost(&self, input: &Direction, output: &Direction) -> Option<usize>;
    fn get_name(&self) -> char;
}
