use crate::coord::Coord;
use crate::crystal_lake::CrystalLake;
use crate::direction::Direction;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WalkResult {
    Stuck,
    Walked,
    Split,
    AtShelter,
}

#[derive(Debug)]
pub struct Walker<'a> {
    lake: &'a CrystalLake,
    pos: Coord,
    pub distance_traveled: usize,
    visited: Vec<Coord>,
    child_walkers: Vec<Walker<'a>>,
}

impl<'a> Walker<'a> {
    pub fn new(lake: &'a CrystalLake, pos: Coord) -> Self {
        Self {
            lake,
            pos,
            distance_traveled: 0,
            visited: vec![pos],
            child_walkers: vec![],
        }
    }

    pub fn get_dist(&self) -> usize {
        debug_assert!(self.child_walkers.len() <= 1);
        if self.child_walkers.is_empty() {
            self.distance_traveled
        } else {
            self.child_walkers[0].get_dist()
        }
    }

    pub fn absorb_child(&mut self, child_idx: usize) {
        let child = self.child_walkers.remove(child_idx);
        self.child_walkers.clear();
        self.pos = child.pos;
        self.distance_traveled = child.distance_traveled;
        let child_visited = &child.visited[self.visited.len()..];
        self.visited.extend_from_slice(child_visited);
    }

    pub fn walk(&mut self) -> WalkResult {
        if !self.child_walkers.is_empty() {
            let mut stuck_children_indicies = vec![];
            'child: for (i, child_walker) in self.child_walkers.iter_mut().enumerate() {
                match child_walker.walk() {
                    WalkResult::AtShelter => {
                        self.absorb_child(i);
                        return WalkResult::AtShelter;
                    }
                    WalkResult::Walked | WalkResult::Split => {}
                    WalkResult::Stuck => stuck_children_indicies.push(i),
                }
            }
            for stuck_child_idx in stuck_children_indicies.into_iter().rev() {
                self.child_walkers.remove(stuck_child_idx);
            }
            match self.child_walkers.len() {
                1 => {
                    self.absorb_child(0);
                }
                0 => return WalkResult::Stuck,
                _ => return WalkResult::Walked,
            }
        }
        if self.lake.is_shelter(self.pos) {
            return WalkResult::AtShelter;
        }
        let possible_directions = self.lake.available_directions_at(self.pos);
        let possible_coords = possible_directions
            .into_iter()
            .filter_map(|dir| {
                let possible_coord = self.lake.get_coord_from_direction(self.pos, dir)?;
                if self.visited.contains(&possible_coord) {
                    None
                } else {
                    Some(possible_coord)
                }
            })
            .collect::<Vec<Coord>>();

        match possible_coords.len() {
            0 => WalkResult::Stuck,
            1 => {
                let new_coord = possible_coords[0];
                self.pos = new_coord;
                self.distance_traveled += 1;
                self.visited.push(new_coord);
                WalkResult::Walked
            }
            _ => {
                let mut new_walkers = Vec::new();
                for new_coord in possible_coords {
                    let mut new_visited_vec = self.visited.clone();
                    new_visited_vec.push(new_coord);
                    new_walkers.push(Walker {
                        lake: self.lake,
                        pos: new_coord,
                        distance_traveled: self.distance_traveled + 1,
                        visited: new_visited_vec,
                        child_walkers: vec![],
                    });
                }
                self.child_walkers = new_walkers;
                WalkResult::Split
            }
        }
    }
}
