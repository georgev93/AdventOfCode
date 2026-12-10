use std::{collections::HashSet, fmt::Display};

use rustc_hash::FxHashSet;

use crate::{coord::Coord, crystal_lake::CrystalLake, direction::Direction};

#[derive(Clone)]
pub struct SingleWalker<'a> {
    pub position: Coord,
    expected_path: Vec<Coord>,
    path_deviation: Vec<Coord>,
    visited: FxHashSet<Coord>,
    lake: &'a CrystalLake,
}

impl std::fmt::Debug for SingleWalker<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "position: {}", self.position)?;
        write!(f, ", --- deviation: ")?;
        for deviation in &self.path_deviation {
            write!(f, "{}, ", deviation)?;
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
    pub fn new(lake: &'a CrystalLake, expected_path: Vec<Coord>) -> Self {
        let mut expected_path = expected_path.into_iter().rev().collect::<Vec<Coord>>();
        let position = expected_path.pop().unwrap();
        let mut visited = FxHashSet::default();
        visited.insert(position);
        Self {
            position,
            expected_path,
            path_deviation: Vec::new(),
            visited,
            lake,
        }
    }

    #[allow(clippy::manual_map)]
    pub fn get_progress_direction(&self) -> Option<Direction> {
        if let Some(last_deviation_coord) = self.path_deviation.last() {
            Some(Direction::from_diff(&self.position, last_deviation_coord))
        } else if let Some(next_progress_coord) = self.expected_path.last() {
            Some(Direction::from_diff(&self.position, next_progress_coord))
        } else {
            None
        }
    }

    pub fn is_on_new_tile(&self) -> bool {
        !self.visited.contains(&self.position)
    }

    pub fn walk(&mut self, dir: &Direction) -> bool {
        self.visited.insert(self.position);
        let Some(new_coord) = self
            .lake
            .get_coord_from_direction(self.position, dir.to_owned())
        else {
            return false;
        };
        if !self.lake.is_walkable_tile(new_coord) {
            return false;
        }
        if let Some(&last_deviation) = self.path_deviation.last() {
            if new_coord == last_deviation {
                self.position = new_coord;
                self.path_deviation.pop();
                return true;
            } else {
                self.path_deviation.push(self.position);
                self.position = new_coord;
                return false;
            }
        }
        if let Some(&next_progress_coord) = self.expected_path.last() {
            if new_coord == next_progress_coord {
                self.position = new_coord;
                self.expected_path.pop();
                return true;
            } else {
                self.path_deviation.push(self.position);
                self.position = new_coord;
                return false;
            }
        }
        self.path_deviation.push(self.position);
        self.position = new_coord;
        false
    }

    pub fn is_sheltered(&self) -> bool {
        self.lake.is_shelter(self.position)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use crate::{
        file_parser::{FileParser, str_split_at_blank_lines},
        multi_walker::MultiWalker,
    };

    macro_rules! c {
        ($x:expr, $y:expr) => {
            Coord { x: $x, y: $y }
        };
    }

    const EXP_PATH_1: [Coord; 8] = [
        c!(1, 1),
        c!(1, 2),
        c!(1, 3),
        c!(1, 4),
        c!(2, 5),
        c!(3, 5),
        c!(4, 5),
        c!(5, 5),
    ];

    const EXP_PATH_2: [Coord; 9] = [
        c!(7, 1),
        c!(8, 1),
        c!(9, 1),
        c!(10, 1),
        c!(11, 1),
        c!(11, 2),
        c!(11, 3),
        c!(11, 4),
        c!(11, 5),
    ];

    const EXP_PATH_3: [Coord; 13] = [
        c!(13, 1),
        c!(13, 2),
        c!(13, 3),
        c!(13, 4),
        c!(13, 5),
        c!(14, 5),
        c!(15, 5),
        c!(15, 4),
        c!(15, 3),
        c!(16, 3),
        c!(17, 3),
        c!(17, 4),
        c!(17, 5),
    ];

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
        let mut walker_wrong_way = SingleWalker::new(&lake1, Vec::from(EXP_PATH_2));
        assert_eq!(
            walker_wrong_way.get_progress_direction().unwrap(),
            Direction::East
        );
        assert!(!walker_wrong_way.walk(&Direction::South));
        assert!(walker_wrong_way.is_on_new_tile());
        assert!(!walker_wrong_way.walk(&Direction::East));
        assert!(!walker_wrong_way.is_on_new_tile());
        assert!(!walker_wrong_way.walk(&Direction::South));
        assert!(walker_wrong_way.is_on_new_tile());
        assert!(walker_wrong_way.walk(&Direction::North));
        assert!(!walker_wrong_way.is_on_new_tile());
        assert!(walker_wrong_way.walk(&Direction::North));
        assert!(!walker_wrong_way.is_on_new_tile());
        assert!(walker_wrong_way.walk(&Direction::East));
        assert!(walker_wrong_way.walk(&Direction::East));
        assert!(walker_wrong_way.walk(&Direction::East));
        assert!(walker_wrong_way.walk(&Direction::East));
        assert!(walker_wrong_way.walk(&Direction::South));
        assert!(walker_wrong_way.walk(&Direction::South));
        assert!(walker_wrong_way.walk(&Direction::South));
        assert!(!walker_wrong_way.is_sheltered());
        assert!(walker_wrong_way.walk(&Direction::South));
        assert!(walker_wrong_way.is_sheltered());
        assert!(walker_wrong_way.get_progress_direction().is_none());

        let mut walker_there_and_back = SingleWalker::new(&lake1, EXP_PATH_2.into());
        assert!(walker_there_and_back.walk(&Direction::East));
        assert!(!walker_there_and_back.walk(&Direction::West));

        let mut walker = SingleWalker::new(&lake1, EXP_PATH_1.into());
        assert_eq!(walker.get_progress_direction(), Some(Direction::South));
    }
}
