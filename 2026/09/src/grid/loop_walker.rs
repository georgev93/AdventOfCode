use rustc_hash::FxHashSet;

use super::Grid;
use crate::{coord::Coord, grid::tile::dirs_from_char};

pub fn loop_count(grid: &Grid, start: Coord) -> Option<usize> {
    let mut step_count = 0;
    let mut curr_coord = start;
    let curr_char = grid.map[curr_coord.y][curr_coord.x];
    let possible_dirs = dirs_from_char(curr_char);
    if possible_dirs.len() != 2 {
        return None;
    }
    let mut curr_dir = possible_dirs[0];
    loop {
        let curr_char = grid.map[curr_coord.y][curr_coord.x];
        let possible_directions = dirs_from_char(curr_char);
        curr_dir = possible_directions
            .into_iter()
            .find(|&d| d != -curr_dir)
            .unwrap();
        let Some(next_coord) = curr_coord.checked_direction(curr_dir, grid.size - 1) else {
            // ran off the map
            return None;
        };
        let next_char = grid.map[next_coord.y][next_coord.x];
        if next_char == '.' || next_char == '#' {
            // ran into uncertainty or a block
            return None;
        }
        if next_coord == start {
            return Some(step_count);
        }
        step_count += 1;
        curr_coord = next_coord;
        // if step_count > 100 {
        //     panic!("Step count exceeded");
        // }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn simple_loop() {
        let input = r"
F--7
|..|
|F7|
LJLJ
            ";
        let grid: Grid = input.into();
        assert_eq!(loop_count(&grid, Coord { x: 0, y: 0 }), Some(13));
        assert_eq!(loop_count(&grid, Coord { x: 1, y: 1 }), None);
    }

    #[test]
    fn broken_loop() {
        let input = r"
F--7
|...
|F7|
LJLJ
            ";
        let grid: Grid = input.into();
        assert_eq!(loop_count(&grid, Coord { x: 0, y: 0 }), None);
    }

    #[test]
    fn blocked_loop() {
        let input = r"
F--7
|..#
|F7|
LJLJ
            ";
        let grid: Grid = input.into();
        assert_eq!(loop_count(&grid, Coord { x: 0, y: 0 }), None);
    }

    #[test]
    fn loop_off_edge() {
        let input = r"
F---
|...
|F7.
LJL-
            ";
        let grid: Grid = input.into();
        assert_eq!(loop_count(&grid, Coord { x: 0, y: 0 }), None);
    }
}
