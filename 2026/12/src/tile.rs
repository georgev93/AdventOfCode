#![allow(clippy::large_const_arrays)]

use std::fmt::Debug;

use crate::{
    direction::Direction,
    edge::{IncomingEdge, OutgoingEdge},
};

use super::grid::Room;

fn edge_to_index(dir: &Direction, offset: usize) -> usize {
    let mut index = offset;
    index += match dir {
        Direction::North => 0,
        Direction::East => 20,
        Direction::South => 40,
        Direction::West => 60,
    };
    index
}

fn index_to_edge(index: usize) -> (Direction, usize) {
    let direction = match index / 20 {
        0 => Direction::North,
        1 => Direction::East,
        2 => Direction::South,
        3 => Direction::West,
        _ => panic!("Weirdly high index in tile"),
    };
    let offset = index % 20;
    (direction, offset)
}

#[allow(clippy::needless_range_loop)]
fn diagonal_fold_array<T: Copy>(input: &mut [Vec<Option<T>>]) {
    let size = input.len();
    for a in 0..size {
        for b in (a + 1)..size {
            let either = input[a][b].or(input[b][a]);
            input[a][b] = either;
            input[b][b] = either;
        }
    }
}

#[derive(Debug, Clone)]
pub struct Tile {
    pub name: char,
    pub is_mundane: bool,
    pub move_cost_arr: [[Option<usize>; 80]; 80],
    pub edges: [[bool; 20]; 4],
}

pub const DOTTILE: Tile = Tile {
    name: '.',
    is_mundane: true,
    move_cost_arr: [[Some(1); 80]; 80],
    edges: [[
        false, false, false, false, false, false, false, false, false, false, true, false, false,
        false, false, false, false, false, false, false,
    ]; 4],
};

pub const OCTTILE: Tile = Tile {
    name: '#',
    is_mundane: true,
    move_cost_arr: [[None; 80]; 80],
    edges: [[false; 20]; 4],
};

impl Tile {
    pub fn move_cost(&self, input: &IncomingEdge, output: &OutgoingEdge) -> Option<usize> {
        use Direction::*;
        if input.dir == output.dir {
            return None;
        }
        let input_idx = edge_to_index(&input.dir, input.offset);
        let output_idx = edge_to_index(&output.dir, input.offset);
        self.move_cost_arr[input_idx][output_idx]
    }

    pub fn is_valid_input(&self, input_edge: &IncomingEdge) -> bool {
        let dir_index = match input_edge.dir {
            Direction::North => 0,
            Direction::East => 1,
            Direction::South => 2,
            Direction::West => 3,
        };
        self.edges[dir_index][input_edge.offset]
    }

    pub fn is_valid_output(&self, output_edge: &OutgoingEdge) -> bool {
        let output_as_input = IncomingEdge {
            dir: output_edge.dir,
            offset: output_edge.offset,
        };
        self.is_valid_input(&output_as_input)
    }

    pub fn get_valid_conns_for_dir(&self, input_dir: Direction) -> Vec<usize> {
        let dir_index = match input_dir {
            Direction::North => 0,
            Direction::East => 1,
            Direction::South => 2,
            Direction::West => 3,
        };
        let mut output = Vec::with_capacity(20);
        for i in 0..20 {
            if self.edges[dir_index][i] {
                output.push(i);
            }
        }
        output
    }
}
