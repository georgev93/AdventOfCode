use std::fmt::Display;

use crate::{coord::Coord, crystal_lake::CrystalLake, direction::Direction};

#[derive(Clone)]
pub struct SingleWalker<'a> {
    pub position: Coord,
    pub visited: Vec<Coord>,
    lake: &'a CrystalLake,
}

impl std::fmt::Debug for SingleWalker<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "position: {}", self.position)?;
        write!(f, ", --- Visited: ")?;
        for visited in &self.visited {
            write!(f, "{}, ", visited)?;
        }
        Ok(())
    }
}

impl Display for SingleWalker<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.position)
    }
}

impl<'a> SingleWalker<'a> {
    pub fn new(lake: &'a CrystalLake, start: Coord) -> Self {
        Self {
            position: start,
            visited: vec![],
            lake,
        }
    }

    pub fn has_already_walked(&self, coord: Coord) -> bool {
        self.visited.contains(&coord)
    }

    pub fn get_walked_directions(&self) -> Vec<Direction> {
        self.lake.available_walked_directions_at(self.position)
    }

    pub fn walk(&mut self, dir: &Direction) {
        let Some(new_coord) = self
            .lake
            .get_coord_from_direction(self.position, dir.to_owned())
        else {
            return;
        };
        if !self.lake.is_walkable_tile(new_coord) {
            return;
        }
        self.visited.push(self.position);
        self.position = new_coord;
    }

    pub fn is_on_walked_tile(&self) -> bool {
        self.lake.is_walkable_tile(self.position)
    }

    pub fn is_on_previously_visited_tile(&self) -> bool {
        self.visited.contains(&self.position) || self.visited.is_empty()
    }

    pub fn is_sheltered(&self) -> bool {
        self.lake.is_shelter(self.position)
    }

    pub fn backtrack(&mut self, backtrack_amount: usize) {
        debug_assert!(backtrack_amount > 0);
        self.visited
            .truncate(self.visited.len().saturating_sub(backtrack_amount - 1));
        self.position = self.visited.pop().unwrap();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use crate::{
        file_parser::{FileParser, str_split_at_blank_lines},
        multi_walker::MultiWalker,
    };

    const TEST_LAKE: &str = r"
###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################
        "
    .trim_ascii();

    #[test]
    fn walking() {
        let lake1 = CrystalLake::from(TEST_LAKE);
        let mut walker = SingleWalker::new(&lake1, Coord { x: 1, y: 1 });
        walker.walk(&Direction::North);
        assert_eq!(walker.position, Coord { x: 1, y: 1 });
        walker.walk(&Direction::East);
        assert_eq!(walker.position, Coord { x: 1, y: 1 });
        walker.walk(&Direction::South);
        assert_eq!(walker.position, Coord { x: 1, y: 2 });
        walker.walk(&Direction::West);
        assert_eq!(walker.position, Coord { x: 1, y: 2 });
    }

    #[test]
    fn get_avail_directions() {
        let lake1 = CrystalLake::from(TEST_LAKE);
        let mut walker = SingleWalker::new(&lake1, Coord { x: 1, y: 1 });
        assert!(!walker.has_already_walked(Coord { x: 1, y: 1 }));
        assert!(!walker.has_already_walked(Coord { x: 1, y: 2 }));
        walker.walk(&Direction::South);
        assert!(walker.has_already_walked(Coord { x: 1, y: 1 }));
        assert!(!walker.has_already_walked(Coord { x: 1, y: 2 }));
        walker.walk(&Direction::East);
        assert!(!walker.has_already_walked(Coord { x: 1, y: 2 }));
    }
}
