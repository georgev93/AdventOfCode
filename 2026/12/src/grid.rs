use std::collections::{self, VecDeque};

use crate::{
    coord::Coord,
    direction::{Direction, WALK_DIRS},
    tile::Tile,
};

#[derive(Debug)]
pub enum GridType {
    Char(Vec<Vec<char>>),
    Tile(Vec<Vec<&'static Tile>>),
}

impl GridType {
    pub fn size(&self) -> usize {
        match self {
            Self::Char(x) => x.len(),
            Self::Tile(x) => x.len(),
        }
    }
}

#[derive(Debug)]
pub struct Room {
    name: char,
    is_mundane: bool,
    grid: GridType,
}

impl Room {
    pub fn from_section(input: &str) -> [Room; 2] {
        let subsections = input.split("\n\n").collect::<Vec<_>>();
        let name: char = subsections[0].as_bytes()[6] as char;
        let recursive_grid = Self::char_grid_from_str(subsections[1]);
        let mundane_grid = Self::char_grid_from_str(subsections[2]);
        [
            Self {
                name: name.to_owned(),
                is_mundane: false,
                grid: GridType::Char(recursive_grid),
            },
            Self {
                name: name.to_owned(),
                is_mundane: true,
                grid: GridType::Char(mundane_grid),
            },
        ]
    }

    fn char_grid_from_str(input: &str) -> Vec<Vec<char>> {
        let mut ret_val = Vec::with_capacity(input.lines().count());
        for line in input.lines() {
            ret_val.push(
                line.as_bytes()
                    .to_owned()
                    .iter()
                    .map(|&b| b as char)
                    .collect(),
            );
        }
        ret_val
    }

    pub fn score_from_coord(&self, start: Coord, in_dir: Direction) -> Vec<Vec<Option<usize>>> {
        let size = self.grid.size();
        let GridType::Tile(tile_grid) = &self.grid else {
            panic!("Grid score was attempted before converted to tiles!");
        };
        let mut scores_and_dirs: Vec<Vec<Option<(Direction, usize)>>> =
            vec![vec![None; size]; size];
        let mut visit_queue: VecDeque<Coord> = VecDeque::new();
        scores_and_dirs[start.y][start.x] = Some((in_dir, 0));
        visit_queue.push_back(start);
        while let Some(last_coord) = visit_queue.pop_front() {
            for dir in WALK_DIRS {
                let Some(new_coord) = last_coord.checked_direction(dir, size) else {
                    continue;
                };

                let new_tile = tile_grid[last_coord.y][last_coord.x];
                let last_tile = tile_grid[last_coord.y][last_coord.x];
                let (last_tile_in_dir, last_tile_starting_score) =
                    scores_and_dirs[last_coord.y][last_coord.x].unwrap();

                let Some(score) = last_tile.move_cost(&last_tile_in_dir, &dir) else {
                    continue;
                };
                scores_and_dirs[new_coord.y][new_coord.x] = Some((dir, score));
                visit_queue.push_back(new_coord);
            }
        }
        scores_and_dirs
            .into_iter()
            .map(|scores_and_dirs_row| {
                scores_and_dirs_row
                    .into_iter()
                    .map(|score_and_dir_opt| score_and_dir_opt.map(|(_, score)| score))
                    .collect()
            })
            .collect()
    }
}
