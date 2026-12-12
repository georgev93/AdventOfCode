use std::fmt::Debug;

use crate::direction::Direction;

use super::grid::Room;

#[derive(Debug, Clone)]
pub struct Tile {
    pub name: char,
    pub is_mundane: bool,
    pub move_cost_arr: [Option<usize>; 6],
    pub edges: [bool; 4],
}

pub const DOTTILE: Tile = Tile {
    name: '.',
    is_mundane: true,
    move_cost_arr: [Some(1); 6],
    edges: [true; 4],
};

pub const OCTTILE: Tile = Tile {
    name: '#',
    is_mundane: true,
    move_cost_arr: [None; 6],
    edges: [false; 4],
};

impl Tile {
    pub fn move_cost(&self, input: &Direction, output: &Direction) -> Option<usize> {
        use Direction::*;
        if input == output {
            return None;
        }
        let mut edges = [input, output];
        edges.sort();
        let [first_edge, second_edge] = edges;
        let move_cost_arr_idx = match (first_edge, second_edge) {
            (North, East) => 0,
            (North, South) => 1,
            (North, West) => 2,
            (East, South) => 3,
            (East, West) => 4,
            (South, West) => 5,
            (_, _) => panic!("Direction sorting didn't work"),
        };
        self.move_cost_arr[move_cost_arr_idx]
    }

    pub fn is_open_edge(&self, input_dir: &Direction) -> bool {
        match input_dir {
            Direction::North => self.edges[0],
            Direction::East => self.edges[1],
            Direction::South => self.edges[2],
            Direction::West => self.edges[3],
        }
    }
}
