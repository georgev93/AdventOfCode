#![allow(clippy::large_const_arrays)]

use std::fmt::Debug;

use crate::{
    direction::Direction,
    edge::{Edge, ExteriorEdge, InteriorEdge},
};

use super::grid::Room;

pub fn edge_to_index(dir: &Direction, offset: usize) -> usize {
    (usize::from(dir) * 20) + offset
}

pub fn index_to_edge(index: usize) -> (Direction, usize) {
    ((index / 20).into(), index % 20)
}

fn dirs_to_move_cost_arr_idx(dir1: &Direction, dir2: &Direction) -> usize {
    let dir1_idx: usize = (*dir1).into();
    let dir2_idx: usize = (*dir2).into();
    let low_idx = dir1_idx.min(dir2_idx);
    let high_idx = dir1_idx.max(dir2_idx);
    match (low_idx, high_idx) {
        (0, 1) => 0,
        (0, 2) => 1,
        (0, 3) => 2,
        (1, 2) => 3,
        (1, 3) => 4,
        (2, 3) => 5,
        (_, _) => panic!("Move Cost Array lookup failure: out of bounds index"),
    }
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
    move_cost_arr: [Option<usize>; 6],
}

pub const DOTTILE: Tile = Tile {
    name: '.',
    move_cost_arr: [Some(1); 6],
};

pub const OCTTILE: Tile = Tile {
    name: '#',
    move_cost_arr: [None; 6],
};

impl Tile {
    pub fn new_empty(name: char) -> Self {
        Tile {
            name,
            move_cost_arr: [None; 6],
        }
    }

    pub fn get_move_cost(&self, input: &impl Edge, output: &impl Edge) -> Option<usize> {
        use Direction::*;

        let input: InteriorEdge = input.to_owned().into();
        let output: InteriorEdge = output.to_owned().into();
        if input.dir == output.dir {
            return None;
        }
        self.move_cost_arr[dirs_to_move_cost_arr_idx(&input.into(), &output.into())]
    }

    pub fn set_move_cost(&mut self, input: &impl Edge, output: &impl Edge, score: Option<usize>) {
        use Direction::*;

        let input: InteriorEdge = input.to_owned().into();
        let output: InteriorEdge = output.to_owned().into();
        if input.dir != output.dir {
            self.move_cost_arr[dirs_to_move_cost_arr_idx(&input.into(), &output.into())] = score;
        }
    }

    pub fn is_valid_edge(&self, input_edge: &impl Edge) -> bool {
        let input_edge: InteriorEdge = input_edge.to_owned().into();
        let relevant_array_indicies = match Direction::from(input_edge) {
            Direction::North => [0, 1, 2],
            Direction::East => [0, 3, 4],
            Direction::South => [1, 3, 5],
            Direction::West => [2, 4, 5],
        };
        relevant_array_indicies
            .into_iter()
            .map(|idx| self.move_cost_arr[idx])
            .any(|mc| mc.is_some())
    }
}
