use super::Walker;
use crate::coord::Coord;
use crate::direction::Direction;
use crate::grid::Grid;

impl<'a> From<&'a Grid> for Walker<'a> {
    fn from(value: &'a Grid) -> Self {
        let starting_coord: Coord;
        let starting_direction: Direction;
        'outer: {
            for i in 0..value.size {
                for x in 0..i {
                    for y in 0..i {
                        let map_value = value.map[y][x];
                        if map_value != '.' && map_value != '#' {
                            starting_coord = Coord { x, y };
                            starting_direction = Direction::options(&map_value)[0];
                            break 'outer;
                        }
                    }
                }
            }
            panic!("Never found a starting coord");
        }
        let mut remaining = (value.size * value.size) - 1;
        for row in &value.map {
            for c in row {
                if c == &'#' {
                    remaining -= 1;
                }
            }
        }
        let visited = vec![vec![None; value.size]; value.size];
        Walker {
            grid: value,
            pos: starting_coord,
            last_dir: -starting_direction,
            path: Vec::with_capacity(remaining),
            visited,
            remaining,
            alternate_paths: vec![],
        }
    }
}
