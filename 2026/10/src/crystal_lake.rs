use std::{cmp::Reverse, collections::BinaryHeap, hash::Hash};

use rustc_hash::FxHashSet;

use crate::{
    coord::Coord,
    direction::{self, Direction, WALK_DIRS},
    walker::Walker,
};

#[derive(Debug, Default, Clone)]
pub struct State {
    pub positions: Vec<Coord>,
    pub steps: usize,
    pub score: usize,
    pub dirs_taken: Vec<Direction>,
}

#[derive(Debug, Default, Clone)]
pub struct SortableState(State);

impl Hash for State {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.positions.hash(state);
    }
}

impl PartialEq for State {
    fn eq(&self, other: &Self) -> bool {
        self.positions == other.positions
    }
}
impl Eq for State {}

impl PartialEq for SortableState {
    fn eq(&self, other: &Self) -> bool {
        self.0.score == other.0.score
    }
}
impl Eq for SortableState {}
impl PartialOrd for SortableState {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}
impl Ord for SortableState {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.0.score.cmp(&other.0.score)
    }
}

#[derive(Clone)]
pub struct CrystalLake {
    pub grid: Vec<Vec<char>>,
    pub robots: Vec<(Coord, Option<Vec<Coord>>)>,
    shelters: Vec<Coord>,
    walked_grid: Vec<Vec<bool>>,
    grid_width: usize,
    ranks: Vec<Vec<Option<usize>>>,
    grid_height: usize,
}

impl std::fmt::Debug for CrystalLake {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        writeln!(f, "{} x {} grid", self.grid_width, self.grid_height)?;
        let mut grid_to_print = self.grid.clone();
        for (y, row) in self.walked_grid.iter().enumerate() {
            for (x, is_walked) in row.iter().enumerate() {
                if *is_walked {
                    grid_to_print[y][x] = 'x';
                }
            }
        }
        for line in grid_to_print {
            let line_as_string: String = line.iter().collect();
            writeln!(f, "{}", line_as_string)?;
        }
        Ok(())
    }
}

impl<T: AsRef<str>> From<T> for CrystalLake {
    fn from(value: T) -> Self {
        let mut grid = Vec::new();
        let mut robots = Vec::new();
        let mut shelters = Vec::new();
        let value = value.as_ref();
        for (y, row) in value.lines().enumerate() {
            let row_as_chars = row.chars().collect::<Vec<char>>();
            for (x, c) in row_as_chars.iter().enumerate() {
                if c == &'@' {
                    robots.push((Coord { x, y }, None));
                } else if c == &'S' {
                    shelters.push(Coord { x, y });
                }
            }
            grid.push(row_as_chars);
        }
        let grid_width = grid[0].len();
        let grid_height = grid.len();

        Self {
            grid,
            robots,
            shelters,
            walked_grid: vec![vec![false; grid_width]; grid_height],
            ranks: vec![vec![None; grid_width]; grid_height],
            grid_width,
            grid_height,
        }
    }
}

impl CrystalLake {
    pub fn available_directions_at(&self, c: Coord) -> Vec<Direction> {
        let mut directions = Vec::new();
        for direction in WALK_DIRS {
            if let Some(possible_coord) = self.get_coord_from_direction(c, direction)
                && self.is_walkable_tile(possible_coord)
            {
                directions.push(direction);
            }
        }
        directions
    }

    pub fn rank_tiles(&mut self) {
        for shelter in self.shelters.iter().cloned() {
            let mut curr = shelter;
            let mut curr_count = 0;
            let mut queue: Vec<(Coord, usize)> = Vec::new();
            loop {
                if self.ranks[curr.y][curr.x].is_none() {
                    self.ranks[curr.y][curr.x] = Some(curr_count);
                    for dir in self.available_directions_at(curr) {
                        queue.push((curr.direction(dir), curr_count + 1));
                    }
                }
                let Some((curr_temp, curr_count_temp)) = queue.pop() else {
                    break;
                };
                curr = curr_temp;
                curr_count = curr_count_temp;
            }
        }
    }

    pub fn get_tile_rank(&self, tile: &Coord) -> Option<usize> {
        self.ranks[tile.y][tile.x]
    }

    pub fn available_walked_directions_at(&self, c: Coord) -> Vec<Direction> {
        let mut directions = Vec::new();
        for direction in WALK_DIRS {
            if let Some(possible_coord) = self.get_coord_from_direction(c, direction)
                && self.walked_grid[possible_coord.y][possible_coord.x]
            {
                directions.push(direction);
            }
        }
        directions
    }

    pub fn get_walkers(&self) -> Vec<Walker<'_>> {
        self.robots
            .iter()
            .map(|&(c, _)| Walker::new(self, c))
            .collect()
    }

    pub fn get_shortest_mult(&self) -> usize {
        let mut curr_positions = Vec::new();
        for robot in &self.robots {
            curr_positions.push(robot.0);
        }
        let mut curr_state = State {
            positions: curr_positions,
            steps: 0,
            score: 1_000_000,
            dirs_taken: vec![],
        };
        let mut state_queue: BinaryHeap<Reverse<SortableState>> = BinaryHeap::new();
        let mut hash_set = FxHashSet::<State>::default();
        hash_set.insert(curr_state.clone());
        loop {
            if curr_state.positions.iter().all(|&p| self.is_shelter(p)) {
                // let mut found_string: String = String::new();
                // curr_state.dirs_taken.iter().for_each(|d| match d {
                //     Direction::North => found_string += "U",
                //     Direction::East => found_string += "R",
                //     Direction::South => found_string += "D",
                //     Direction::West => found_string += "L",
                //     _ => panic!("Bad dir"),
                // });
                // dbg!(found_string);
                return curr_state.steps;
            }
            WALK_DIRS
                .iter()
                .map(|dir| {
                    let ret_val = curr_state
                        .positions
                        .iter()
                        .map(|p| {
                            let new_pos = p.direction(dir.to_owned());
                            if self.is_walkable_tile(new_pos) {
                                new_pos
                            } else {
                                p.to_owned()
                            }
                        })
                        .collect::<Vec<Coord>>();
                    (ret_val, dir)
                })
                .for_each(|(positions, direction)| {
                    // dbg!("Trying");
                    // dbg!(&positions);
                    if let Some(current_score) = positions
                        .iter()
                        .map(|pos| self.get_tile_rank(pos))
                        .try_fold(0, |acc, x| Some(acc.max(x?)))
                    {
                        let mut dirs_taken = curr_state.dirs_taken.clone();
                        dirs_taken.push(direction.to_owned());
                        let state_for_queue = State {
                            positions,
                            steps: curr_state.steps + 1,
                            score: current_score + curr_state.steps + 1,
                            dirs_taken,
                        };
                        // if hash_set.get(&state_for_queue).is_some() {
                        //     return;
                        // }
                        if let Some(existing_hash) = hash_set.get(&state_for_queue)
                            && existing_hash.score <= state_for_queue.score
                        {
                            // dbg!("Existing hash found and is better!");
                            // dbg!(existing_hash.score);
                            // dbg!(state_for_queue.score);
                            return;
                        }
                        hash_set.replace(state_for_queue.clone());
                        // dbg!("Success");
                        // dbg!(current_score);
                        // dbg!(curr_state.steps + 1);
                        // dbg!(&positions);
                        // dbg!(&state_for_queue);
                        state_queue.push(Reverse(SortableState(state_for_queue)))
                    }
                });
            let Some(Reverse(next_state)) = state_queue.pop() else {
                panic!("Queue empty: Could not find solution");
            };
            curr_state = next_state.0;
        }
    }

    pub fn record_walked_tiles(&mut self, walked_coords: &[Coord]) {
        let start = walked_coords[0];
        for (robot_start, path_opt) in self.robots.iter_mut() {
            if *robot_start == start {
                *path_opt = Some(walked_coords.into());
            }
        }
        for coord in walked_coords {
            self.walked_grid[coord.y][coord.x] = true;
        }
    }

    #[allow(clippy::if_same_then_else)]
    pub fn get_coord_from_direction(&self, c: Coord, d: Direction) -> Option<Coord> {
        use Direction::*;
        if c.x == 0 && (d == West || d == SouthWest || d == NorthWest) {
            return None;
        } else if c.x >= self.grid_width - 1 && (d == East || d == SouthEast || d == NorthEast) {
            return None;
        }
        if c.y == 0 && (d == North || d == NorthEast || d == NorthWest) {
            return None;
        } else if c.y >= self.grid_height - 1 && (d == South || d == SouthEast || d == SouthWest) {
            return None;
        }
        Some(c.direction(d))
    }

    pub fn is_walkable_tile(&self, c: Coord) -> bool {
        match self.grid[c.y][c.x] {
            '.' | '@' | 'S' => true,
            '#' => false,
            _ => panic!("Weird char encountered"),
        }
    }

    pub fn is_shelter(&self, c: Coord) -> bool {
        matches!(self.grid[c.y][c.x], 'S')
    }
}
