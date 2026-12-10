mod single_walker;

use crate::{
    coord::Coord,
    crystal_lake::CrystalLake,
    direction::{Direction, WALK_DIRS},
};
use single_walker::SingleWalker;

pub struct MultiWalker<'a> {
    lake: &'a CrystalLake,
    walkers: Vec<SingleWalker<'a>>,
    steps: u64,
}

impl<'a> From<&'a CrystalLake> for MultiWalker<'a> {
    fn from(value: &'a CrystalLake) -> Self {
        let mut single_walkers = Vec::new();
        for robot_start in &value.robots {
            single_walkers.push(SingleWalker::new(value, robot_start.to_owned()));
        }
        Self {
            lake: value,
            walkers: single_walkers,
            steps: 0,
        }
    }
}

impl MultiWalker<'_> {
    fn get_availible_dirs(&self) -> Vec<Direction> {
        let mut dirs_for_walkers: Vec<Vec<Direction>> = Vec::new();
        for walker in &self.walkers {
            dirs_for_walkers.push(walker.get_walked_directions());
        }
        let mut possible_dirs = dirs_for_walkers
            .into_iter()
            .flatten()
            .collect::<Vec<Direction>>();
        possible_dirs.sort();
        possible_dirs.dedup();
        possible_dirs
    }

    fn move_all(&mut self, dir: &Direction) -> bool {
        let mut at_least_one_on_walked_tile = false;
        let mut none_on_previously_visited_tile = true;
        for walker in self.walkers.iter_mut() {
            walker.walk(dir);
            at_least_one_on_walked_tile |= walker.is_on_walked_tile();
            none_on_previously_visited_tile &= !walker.is_on_previously_visited_tile();
        }
        at_least_one_on_walked_tile && none_on_previously_visited_tile
    }
}
