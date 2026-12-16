mod deduce_lookahead;
mod instantiation;
mod loop_walker;
mod scoring;
pub mod tile;
// mod walker;

use rustc_hash::FxHashSet;

use crate::coord::Coord;
use crate::direction::Direction;
use crate::possibility::{Possibilities, Possibility};
// pub use walker::Walker;

#[derive(Clone)]
pub struct Grid {
    pub map: Vec<Vec<char>>,
    pub size: usize,
    pub burnt: FxHashSet<Coord>,
    pub needs_connection: FxHashSet<Coord>,
    pub usable_tiles: usize,
}

impl PartialEq for Grid {
    fn eq(&self, other: &Self) -> bool {
        self.map == other.map
    }
}

impl Eq for Grid {}

impl std::fmt::Debug for Grid {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        writeln!(f, "{} x {} grid", self.size, self.size)?;
        for line in &self.map {
            let line_as_string: String = line.iter().collect();
            writeln!(f, "{}", line_as_string)?;
        }
        // Needed connections
        // for coord in &self.needs_connection {
        //     writeln!(f, "({}, {})", coord.x, coord.y)?;
        // }
        Ok(())
    }
}

impl Grid {
    fn get_possibilities(&self, coord: Coord) -> Option<Possibilities> {
        let curr_char = self.map[coord.y][coord.x];
        if curr_char != '.' {
            return None;
        }
        let north_possibility: Possibility = if coord.y == 0 {
            Possibility::No
        } else {
            match self.map[coord.y - 1][coord.x] {
                '|' | '7' | 'F' => Possibility::Must,
                '.' => Possibility::Maybe,
                '#' | '-' | 'L' | 'J' => Possibility::No,
                other => panic!("Other char encountered: {other}"),
            }
        };
        let west_possibility: Possibility = if coord.x == 0 {
            Possibility::No
        } else {
            match self.map[coord.y][coord.x - 1] {
                '-' | 'L' | 'F' => Possibility::Must,
                '.' => Possibility::Maybe,
                '#' | '|' | '7' | 'J' => Possibility::No,
                other => panic!("Other char encountered: {other}"),
            }
        };
        let south_possibility: Possibility = if coord.y >= self.size - 1 {
            Possibility::No
        } else {
            match self.map[coord.y + 1][coord.x] {
                '|' | 'L' | 'J' => Possibility::Must,
                '.' => Possibility::Maybe,
                '#' | '-' | '7' | 'F' => Possibility::No,
                other => panic!("Other char encountered: {other}"),
            }
        };
        let east_possibility: Possibility = if coord.x >= self.size - 1 {
            Possibility::No
        } else {
            match self.map[coord.y][coord.x + 1] {
                '-' | '7' | 'J' => Possibility::Must,
                '.' => Possibility::Maybe,
                '#' | '|' | 'F' | 'L' => Possibility::No,
                other => panic!("Other char encountered: {other}"),
            }
        };
        Some(Possibilities {
            n: north_possibility,
            e: east_possibility,
            s: south_possibility,
            w: west_possibility,
        })
    }

    fn evaluate_tile(&mut self, coord: Coord) -> bool {
        let Some(possibilities) = self.get_possibilities(coord) else {
            return false;
        };
        let Some(new_char) = possibilities.get_char_opt() else {
            return false;
        };
        self.assess_if_neighbors_need_connection(coord, possibilities);
        self.set_tile(coord, new_char);
        true
    }

    fn assess_if_neighbors_need_connection(&mut self, coord: Coord, possibilities: Possibilities) {
        if let Some(north_coord) = coord.checked_direction(Direction::North, self.size - 1)
            && possibilities.n != Possibility::No
            && self.burnt.contains(&north_coord)
        {
            self.needs_connection.insert(north_coord);
        }
        if let Some(east_coord) = coord.checked_direction(Direction::East, self.size - 1)
            && possibilities.e != Possibility::No
            && self.burnt.contains(&east_coord)
        {
            self.needs_connection.insert(east_coord);
        }
        if let Some(south_coord) = coord.checked_direction(Direction::South, self.size - 1)
            && possibilities.s != Possibility::No
            && self.burnt.contains(&south_coord)
        {
            self.needs_connection.insert(south_coord);
        }
        if let Some(west_coord) = coord.checked_direction(Direction::West, self.size - 1)
            && possibilities.w != Possibility::No
            && self.burnt.contains(&west_coord)
        {
            self.needs_connection.insert(west_coord);
        }
    }

    fn set_tile(&mut self, coord: Coord, c: char) {
        self.map[coord.y][coord.x] = c;
        self.burnt.remove(&coord);
        self.needs_connection.remove(&coord);
    }

    fn clear_tile(&mut self, coord: Coord) {
        self.map[coord.y][coord.x] = '.';
        self.burnt.insert(coord);
        self.needs_connection.insert(coord);
    }

    pub fn deduce_once(&mut self) -> bool {
        let mut ret_val = false;
        // let needs_connection_clone = self.needs_connection.clone();
        // for coord in needs_connection_clone {
        //     ret_val |= self.evaluate_tile(coord);
        // }
        for x in 0..(self.size) {
            for y in 0..(self.size) {
                ret_val |= self.evaluate_tile(Coord { x, y });
            }
        }
        ret_val
    }

    pub fn deduce(&mut self) {
        while self.deduce_once() {}
    }

    pub fn deduce_lookahead_all(&mut self) -> bool {
        let mut ret_val = false;
        // let needs_connection_clone = self.needs_connection.clone();
        // for coord in needs_connection_clone {
        for x in 0..(self.size) {
            for y in 0..(self.size) {
                for dir in [
                    Direction::North,
                    Direction::East,
                    Direction::South,
                    Direction::West,
                ] {
                    ret_val |= self.deduce_lookahead(Coord { x, y }, dir);
                }
            }
        }
        // }
        ret_val
    }
}

#[cfg(test)]
pub mod tests {
    use crate::file_parser::FileParser;

    use super::*;

    pub fn grid_from_file(file_name: impl AsRef<str>) -> Grid {
        let file = FileParser::new(file_name.as_ref());
        Grid::from(file.get_str())
    }

    #[test]
    fn grid_conversion() {
        let mut ex1 = grid_from_file("data/example1.txt");
        ex1.deduce();
        assert_eq!(ex1, grid_from_file("data/example1_solved.txt"));

        let mut ex3 = grid_from_file("data/example3.txt");
        ex3.deduce();
        assert_eq!(ex3, grid_from_file("data/example3_solved.txt"));
    }
}
