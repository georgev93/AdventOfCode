mod single_walker;

use std::cell::RefCell;
use std::rc::Rc;

use crate::{
    coord::Coord,
    crystal_lake::CrystalLake,
    direction::{Direction, WALK_DIRS},
};
use rustc_hash::FxHashSet;
use single_walker::SingleWalker;

#[derive(Clone)]
pub struct MultiWalker<'a> {
    lake: &'a CrystalLake,
    pub walkers: Vec<SingleWalker<'a>>,
    seen_walker_positions: Rc<RefCell<FxHashSet<Vec<Coord>>>>,
    children: Vec<MultiWalker<'a>>,
    pub moves: Vec<Direction>,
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

impl std::fmt::Display for MultiWalker<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut lake_grid = self.lake.grid.clone();
        writeln!(f, "Steps: {}", self.steps)?;
        if self.children.is_empty() {
            for coord in self.walkers.iter().map(|w| w.position) {
                lake_grid[coord.y][coord.x] = 'W';
            }
            for line in lake_grid {
                let line_as_string: String = line.iter().collect();
                writeln!(f, "{}", line_as_string)?;
            }
        } else {
            writeln!(f, "Children: {}", self.children.len())?;
            for child in &self.children {
                writeln!(f, "{}", child)?;
            }
        }
        // writeln!(f, "CHILDREN:")?;
        // for child in &self.children {
        //     writeln!(f, "{}", child)?;
        // }
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MultiWalkResult {
    Stuck,
    Walked,
    Finished,
}

impl<'a> MultiWalker<'a> {
    pub fn new(lake: &'a CrystalLake, seen_positions: Rc<RefCell<FxHashSet<Vec<Coord>>>>) -> Self {
        let mut single_walkers = Vec::new();
        for (_, path) in &lake.robots {
            single_walkers.push(SingleWalker::new(lake, path.as_ref().unwrap().to_owned()));
        }
        Self {
            lake,
            walkers: single_walkers,
            children: vec![],
            seen_walker_positions: seen_positions,
            moves: Vec::new(),
            steps: 0,
        }
    }

    fn get_availible_dirs(&self) -> Vec<Direction> {
        // let mut dirs_for_walkers: Vec<Direction> = Vec::new();
        // for walker in &self.walkers {
        //     if let Some(progress_direction) = walker.get_progress_direction() {
        //         dirs_for_walkers.push(progress_direction);
        //     }
        // }
        // dirs_for_walkers.sort();
        // dirs_for_walkers.dedup();
        // dirs_for_walkers
        vec![
            Direction::North,
            Direction::East,
            Direction::South,
            Direction::West,
        ]
    }

    fn move_all(&mut self, dir: &Direction) -> MultiWalkResult {
        let mut any_progress_was_made = false;
        // let mut any_new_tiles = false;
        for walker in self.walkers.iter_mut() {
            any_progress_was_made |= walker.walk(dir);
            // any_new_tiles |= walker.is_on_new_tile();
        }
        self.steps += 1;
        if self.walkers.iter().all(SingleWalker::is_sheltered) {
            self.moves.push(dir.to_owned());
            // self.print_moves();
            return MultiWalkResult::Finished;
        }
        // if !any_progress_was_made {
        //     return MultiWalkResult::Stuck;
        // }
        let mut current_walker_positions = Vec::new();
        for walker in &self.walkers {
            current_walker_positions.push(walker.position);
        }
        if !self
            .seen_walker_positions
            .borrow_mut()
            .insert(current_walker_positions)
        {
            return MultiWalkResult::Stuck;
        }
        self.moves.push(dir.to_owned());
        MultiWalkResult::Walked
    }

    pub fn print_moves(&self) {
        if !self.children.is_empty() {
            for child in &self.children {
                child.print_moves();
            }
            return;
        }
        let mut move_str: String = String::new();
        for dir in &self.moves {
            move_str += match dir {
                Direction::North => "U",
                Direction::East => "R",
                Direction::South => "D",
                Direction::West => "L",
                _ => panic!("How"),
            };
        }
        println!("{}", move_str);
    }

    fn absorb_child(&mut self, child_index: usize) {
        let child = self.children.remove(child_index);
        self.children.clear();
        self.steps = child.steps;
        self.walkers = child.walkers;
        self.moves = child.moves;
        self.seen_walker_positions = child.seen_walker_positions;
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
                            MultiWalkResult::Walked => self.children.push(new_child),
                            MultiWalkResult::Finished => {
                                self.absorb_other(new_child);
                                return MultiWalkResult::Finished;
                            }
                        }
                    }
                    self.walkers.clear();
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
                    // self.print_moves();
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
