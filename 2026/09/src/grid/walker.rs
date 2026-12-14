mod instantiation;
mod scoring;
mod walk;

use crate::{coord::Coord, direction::Direction};

use super::Grid;

#[derive(Debug)]
pub struct Walker<'a> {
    grid: &'a Grid,
    visited: Vec<Vec<Option<char>>>,
    path: Vec<(Coord, Direction)>,
    pos: Coord,
    last_dir: Direction,
    remaining: usize,
    alternate_paths: Vec<(usize, Direction)>,
}

fn visit(visited_map: &mut [Vec<bool>], coord: Coord) -> bool {
    let tile_ref = &mut visited_map[coord.y][coord.x];
    if *tile_ref {
        false
    } else {
        *tile_ref = true;
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn visit_tests() {
        let mut grid = vec![vec![false, true], vec![false, false]];
        assert!(visit(&mut grid, Coord { x: 0, y: 0 }));
        assert!(!visit(&mut grid, Coord { x: 1, y: 0 }));
        assert_eq!(grid, vec![vec![true, true], vec![false, false]]);
    }
}
