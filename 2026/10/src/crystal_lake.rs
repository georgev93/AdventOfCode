use crate::{
    coord::Coord,
    direction::{Direction, WALK_DIRS},
    walker::Walker,
};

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

    pub fn get_tile_rank(&self, tile: Coord) -> Option<usize> {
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
