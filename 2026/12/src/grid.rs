use std::collections::{self, VecDeque};

use crate::{
    coord::Coord,
    direction::{Direction, WALK_DIRS},
    edge::{EdgeScores, IncomingEdge, OutgoingEdge},
    tile::{Tile, edge_to_index},
};

#[derive(Debug)]
pub enum GridType<'a> {
    Char(Vec<Vec<char>>),
    Tile(Vec<Vec<&'a Tile>>),
}

impl GridType<'_> {
    pub fn size(&self) -> usize {
        match self {
            Self::Char(x) => x.len(),
            Self::Tile(x) => x.len(),
        }
    }
}

#[derive(Debug)]
pub struct Room<'a> {
    name: char,
    is_mundane: bool,
    grid: GridType<'a>,
}

impl<'a> Room<'a> {
    pub fn from_section(input: &'a str) -> [Room<'a>; 2] {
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

    pub fn convert_chars_to_tiles(&mut self, tile_lookup: &'a [Tile]) {
        let GridType::Char(char_grid) = &self.grid else {
            panic!("Tried to convert chars to tiles but this grid is already tiles");
        };
        let tile_grid: Vec<Vec<&Tile>> = char_grid
            .iter()
            .map(|char_grid_row| {
                char_grid_row
                    .iter()
                    .map(|c| self.tile_ref_from_char(c.to_owned(), tile_lookup))
                    .collect()
            })
            .collect();
        self.grid = GridType::Tile(tile_grid);
    }

    fn tile_ref_from_char(&self, c: char, tile_lookup: &'a [Tile]) -> &'a Tile {
        let mut tile_opt: Option<&Tile> = None;
        for input_tile in tile_lookup {
            if input_tile.name == c && input_tile.is_mundane == self.is_mundane {
                tile_opt = Some(input_tile);
            }
        }
        let Some(tile) = tile_opt else {
            panic!("Tile not found during lookup!");
        };
        tile
    }

    pub fn scores_from_edge(&self, incoming: &IncomingEdge) -> Vec<EdgeScores> {
        let size = self.grid.size();
        let start: Coord = incoming.as_coord(size);
        let GridType::Tile(tile_grid) = &self.grid else {
            panic!("Grid score was attempted before converted to tiles!");
        };
        let mut scores_and_dirs: Vec<Vec<Option<(IncomingEdge, usize)>>> =
            vec![vec![None; size]; size];
        let mut visit_queue: VecDeque<Coord> = VecDeque::new();
        scores_and_dirs[start.y][start.x] = Some((incoming.to_owned(), 0));
        visit_queue.push_back(start);
        while let Some(last_coord) = visit_queue.pop_front() {
            for dir in WALK_DIRS {
                let Some(new_coord) = last_coord.checked_direction(dir, size - 1) else {
                    continue;
                };
                let new_tile = tile_grid[new_coord.y][new_coord.x];
                let last_tile = tile_grid[last_coord.y][last_coord.x];

                for offset in new_tile.get_valid_conns_for_dir(dir) {
                    let exit_edge = OutgoingEdge::new(dir, offset);
                    if !(last_tile.is_valid_output(&exit_edge)
                        && new_tile.is_valid_input(&-exit_edge))
                    {
                        continue;
                    }
                    let (last_tile_incoming_edge, last_tile_starting_score) =
                        scores_and_dirs[last_coord.y][last_coord.x].unwrap();

                    let Some(score) = last_tile.move_cost(&last_tile_incoming_edge, &exit_edge)
                    else {
                        continue;
                    };
                    scores_and_dirs[new_coord.y][new_coord.x] =
                        Some((-exit_edge, last_tile_starting_score + score));
                    visit_queue.push_back(new_coord);
                }
            }
        }
        scores_and_dirs[start.y][start.x] = None;
        let output = [
            EdgeScores {
                dir: Direction::North,
                scores: scores_and_dirs
                    .first()
                    .unwrap()
                    .iter()
                    .map(|inner| inner.map(|(_, score)| score))
                    .collect(),
            },
            EdgeScores {
                dir: Direction::East,
                scores: scores_and_dirs
                    .iter()
                    .map(|row| row.last().unwrap().map(|(_, score)| score))
                    .collect(),
            },
            EdgeScores {
                dir: Direction::South,
                scores: scores_and_dirs
                    .last()
                    .unwrap()
                    .iter()
                    .map(|inner| inner.map(|(_, score)| score))
                    .collect(),
            },
            EdgeScores {
                dir: Direction::West,
                scores: scores_and_dirs
                    .iter()
                    .map(|row| row.first().unwrap().map(|(_, score)| score))
                    .collect(),
            },
        ];
        output.into_iter().filter(|es| !es.is_empty()).collect()
    }

    pub fn make_into_tile(&self) -> Tile {
        let GridType::Tile(grid) = &self.grid else {
            panic!("Tried to make a char grid into a tile");
        };
        let size = grid.len();
        // TODO: BIG ASSUMPTION. Once you zoom out enough the smaller connections don't matter?
        let mut north_edge_iter = grid
            .first()
            .unwrap()
            .iter()
            .map(|t| !t.get_valid_conns_for_dir(Direction::North).is_empty());
        let mut east_edge_iter = grid
            .iter()
            .map(|row| row.last().unwrap())
            .map(|t| !t.get_valid_conns_for_dir(Direction::East).is_empty());
        let mut south_edge_iter = grid
            .iter()
            .map(|row| row.first().unwrap())
            .map(|t| !t.get_valid_conns_for_dir(Direction::South).is_empty());
        let mut west_edge_iter = grid
            .first()
            .unwrap()
            .iter()
            .map(|t| !t.get_valid_conns_for_dir(Direction::West).is_empty());
        let edges: [[bool; 20]; 4] = [
            std::array::from_fn(|_| north_edge_iter.next().unwrap_or(false)),
            std::array::from_fn(|_| east_edge_iter.next().unwrap_or(false)),
            std::array::from_fn(|_| south_edge_iter.next().unwrap_or(false)),
            std::array::from_fn(|_| west_edge_iter.next().unwrap_or(false)),
        ];
        let mut move_cost_arr: [[Option<usize>; 80]; 80] = [[None; 80]; 80];
        for (dir_idx, edge) in edges.iter().enumerate() {
            for (connection_offset, is_valid) in edge.iter().enumerate() {
                if !is_valid {
                    continue;
                }
                let incoming_edge = IncomingEdge::new(dir_idx.into(), connection_offset);
                let incoming_edge_idx = edge_to_index(&dir_idx.into(), connection_offset);
                if move_cost_arr[incoming_edge_idx].iter().any(|x| x.is_some()) {
                    continue;
                }
                let scored_edges = self.scores_from_edge(&incoming_edge);
                for scored_edge in scored_edges {
                    for (edge, score) in scored_edge.as_incoming_edges() {
                        let conn1_idx = edge_to_index(&incoming_edge.dir, incoming_edge.offset);
                        let conn2_idx = edge_to_index(&edge.dir, edge.offset);
                        move_cost_arr[conn1_idx][conn2_idx] = Some(score);
                        move_cost_arr[conn2_idx][conn1_idx] = Some(score);
                    }
                }
            }
        }
        Tile {
            name: self.name,
            is_mundane: self.is_mundane,
            move_cost_arr,
            edges,
        }
    }
}
