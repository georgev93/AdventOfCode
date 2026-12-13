use std::{
    collections::{self, VecDeque},
    usize,
};

use crate::{
    coord::Coord,
    direction::{Direction, WALK_DIRS},
    edge::{Edge, EdgeScores, ExteriorEdge, InteriorEdge},
    tile::{Tile, edge_to_index},
};

#[derive(Debug, Clone)]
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

#[derive(Debug, Clone)]
pub struct Room<'a> {
    pub name: char,
    pub is_mundane: bool,
    pub grid: GridType<'a>,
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
            if input_tile.name == c {
                tile_opt = Some(input_tile);
            }
        }
        let Some(tile) = tile_opt else {
            panic!("Tile not found during lookup!");
        };
        tile
    }

    pub fn scores_from_edge(&self, incoming: &InteriorEdge) -> EdgeScores<InteriorEdge> {
        let size = self.grid.size();
        let start: Coord = incoming.as_coord(size);
        let GridType::Tile(tile_grid) = &self.grid else {
            panic!("Grid score was attempted before converted to tiles!");
        };
        let mut scores_and_dirs: Vec<Vec<EdgeScores<InteriorEdge>>> =
            vec![vec![EdgeScores::new_empty(); size]; size];
        let mut visit_queue: VecDeque<Coord> = VecDeque::new();
        scores_and_dirs[start.y][start.x].try_add_score(incoming.to_owned(), 0);
        visit_queue.push_back(start);
        while let Some(last_coord) = visit_queue.pop_front() {
            for dir in WALK_DIRS {
                let Some(new_coord) = last_coord.checked_direction(dir, size - 1) else {
                    continue;
                };
                let new_tile = tile_grid[new_coord.y][new_coord.x];
                let last_tile = tile_grid[last_coord.y][last_coord.x];

                let exit_edge = InteriorEdge::from(dir);
                let entering_edge = ExteriorEdge::from(dir);
                if !(last_tile.is_valid_edge(&exit_edge) && new_tile.is_valid_edge(&entering_edge))
                {
                    continue;
                }
                let edge_scores_for_last_tile = &scores_and_dirs[last_coord.y][last_coord.x];

                for (last_tile_entering_edge, existing_score) in
                    edge_scores_for_last_tile.as_interior_edges_vec()
                {
                    if let Some(score) =
                        last_tile.get_move_cost(&last_tile_entering_edge, &exit_edge)
                        && scores_and_dirs[new_coord.y][new_coord.x]
                            .try_add_score(entering_edge, score + existing_score)
                    {
                        visit_queue.push_back(new_coord);
                    }
                }
            }
        }

        // if self.name == 'T' && !self.is_mundane {
        //     dbg!(incoming);
        //     dbg!(&scores_and_dirs);
        // }
        scores_and_dirs[start.y][start.x] = EdgeScores::new_empty();
        let mut grid_as_tile_scores = EdgeScores::<InteriorEdge>::new_empty();
        for dir in WALK_DIRS
            .iter()
            .filter(|&dir| dir != &Direction::from(incoming))
        {
            let edge = InteriorEdge::from(dir);
            let edge_coord = edge.as_coord(size);
            let edge_tile = tile_grid[edge_coord.y][edge_coord.x];
            let edge_tile_edge_scores = &scores_and_dirs[edge_coord.y][edge_coord.x];
            let mut min_score: Option<usize> = None;
            for (scored_interior_edge, score) in edge_tile_edge_scores.as_interior_edges_vec() {
                let current_best = min_score.unwrap_or(usize::MAX);
                if let Some(new_score) = edge_tile.get_move_cost(&edge, &scored_interior_edge)
                    && new_score < current_best
                {
                    min_score = Some(new_score + score);
                }
            }
            if let Some(score) = min_score {
                grid_as_tile_scores.try_add_score(edge, score);
            }
        }
        grid_as_tile_scores
    }

    pub fn make_into_tile(&self) -> Tile {
        let GridType::Tile(grid) = &self.grid else {
            panic!("Tried to make a char grid into a tile");
        };
        let mut out_tile = Tile::new_empty(self.name);
        let size = grid.len();
        for input_dir in [Direction::North, Direction::East, Direction::South] {
            let input_edge = InteriorEdge::from(&input_dir);
            let scored_output_edges = self.scores_from_edge(&input_edge).as_interior_edges_vec();
            for (output_edge, score) in scored_output_edges {
                out_tile.set_move_cost(&input_edge, &output_edge, Some(score));
            }
        }
        out_tile
    }
}
