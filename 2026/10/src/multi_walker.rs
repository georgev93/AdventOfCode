mod single_walker;

use crate::{
    coord::Coord,
    crystal_lake::CrystalLake,
    direction::{Direction, WALK_DIRS},
};
use single_walker::SingleWalker;

#[derive(Clone)]
pub struct MultiWalker<'a> {
    lake: &'a CrystalLake,
    pub walkers: Vec<SingleWalker<'a>>,
    children: Vec<MultiWalker<'a>>,
    pub steps: u64,
}

impl std::fmt::Debug for MultiWalker<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        writeln!(f, "{} steps", self.steps)?;
        writeln!(f, "    Walkers: ")?;
        for walker in &self.walkers {
            writeln!(f, "        {:?}, ", walker)?;
        }
        writeln!(f, "    Children: ")?;
        for child in &self.children {
            writeln!(f, "        {:?}", child)?;
        }
        writeln!(f)?;
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MultiWalkResult {
    Stuck,
    Walked,
    Finished,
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
            children: vec![],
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

    fn move_all(&mut self, dir: &Direction) -> MultiWalkResult {
        let mut at_least_one_on_walked_tile = false;
        let mut at_least_one_on_unvisited_tile = false;
        // dbg!(dir);
        for walker in self.walkers.iter_mut() {
            walker.walk(dir);
            at_least_one_on_walked_tile |= walker.is_on_walked_tile();
            at_least_one_on_unvisited_tile |= !walker.is_on_previously_visited_tile();
        }
        // dbg!(at_least_one_on_walked_tile);
        // dbg!(at_least_one_on_unvisited_tile);
        let is_valid_move = at_least_one_on_walked_tile && at_least_one_on_unvisited_tile;
        if !is_valid_move {
            return MultiWalkResult::Stuck;
        }
        if self.walkers.iter().all(SingleWalker::is_sheltered) {
            return MultiWalkResult::Finished;
        }
        self.steps += 1;
        MultiWalkResult::Walked
    }

    fn absorb_child(&mut self, child_index: usize) {
        let child = self.children.remove(child_index);
        self.children.clear();
        self.steps = child.steps;
        self.walkers = child.walkers;
    }

    pub fn get_num_of_children(&self) -> u64 {
        if self.children.is_empty() {
            return 1;
        }
        let mut ret_val = 0;
        for child in &self.children {
            ret_val += child.get_num_of_children();
        }
        ret_val
    }

    fn absorb_other(&mut self, other: Self) {
        self.children.clear();
        self.steps = other.steps;
        self.walkers = other.walkers;
    }

    pub fn progress(&mut self) -> MultiWalkResult {
        if self.children.is_empty() {
            let availble_dirs = self.get_availible_dirs();
            return match availble_dirs.len() {
                0 => MultiWalkResult::Stuck,
                1 => {
                    let next_dir = availble_dirs[0];
                    self.move_all(&next_dir)
                }
                _ => {
                    for dir in availble_dirs {
                        let mut new_child = self.clone();
                        new_child.children.clear();
                        match new_child.move_all(&dir) {
                            MultiWalkResult::Stuck => {}
                            MultiWalkResult::Walked => {
                                // dbg!(&new_child);
                                self.children.push(new_child)
                            }
                            MultiWalkResult::Finished => {
                                self.absorb_other(new_child);
                                dbg!("Finished");
                                return MultiWalkResult::Finished;
                            }
                        }
                    }
                    if self.children.is_empty() {
                        MultiWalkResult::Stuck
                    } else {
                        MultiWalkResult::Walked
                    }
                }
            };
        }
        let mut stuck_children_indicies = Vec::new();
        for (idx, child) in self.children.iter_mut().enumerate() {
            match child.progress() {
                MultiWalkResult::Stuck => {
                    stuck_children_indicies.push(idx);
                }
                MultiWalkResult::Walked => {}
                MultiWalkResult::Finished => {
                    self.absorb_child(idx);
                    return MultiWalkResult::Finished;
                }
            }
        }
        for idx in stuck_children_indicies.into_iter().rev() {
            self.children.remove(idx);
        }
        if self.children.is_empty() {
            MultiWalkResult::Stuck
        } else {
            MultiWalkResult::Walked
        }
    }
}
