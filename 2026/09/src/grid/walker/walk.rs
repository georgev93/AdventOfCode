use super::Walker;
use crate::grid::tile::*;
use crate::{coord::Coord, direction::Direction};

impl Walker<'_> {
    pub fn walk(&mut self) -> bool {
        if self.remaining == 0 {
            return false;
        }
        let curr_char = self.get_curr_tile();
        let possible_coords_and_dirs = Direction::options(&curr_char)
            .into_iter()
            .filter(|dir| dir != &-self.last_dir)
            .filter_map(|dir| {
                self.pos
                    .checked_direction(dir.to_owned(), self.visited.len())
                    .map(|new_coord| (dir, new_coord))
            })
            .collect::<Vec<(Direction, Coord)>>();

        match possible_coords_and_dirs.len() {
            0 => return false,
            1 => {
                let (new_dir, new_coord) = possible_coords_and_dirs[0];
                self.set_curr_tile_from_grid();
                self.path.push((self.pos, self.last_dir));
                self.pos = new_coord;
                self.last_dir = new_dir;
                self.remaining -= 1;
            }
            n => {
                for (possible_dir, _) in possible_coords_and_dirs {
                    self.alternate_paths.push((self.remaining, possible_dir));
                }
                let (_, new_dir) = self.alternate_paths.pop().unwrap();
                let new_coord = self.pos.direction(new_dir);
                let possible_char = char_from_dirs(&-self.last_dir, &new_dir);
                self.set_curr_tile(possible_char);
                self.path.push((self.pos, self.last_dir));
                self.pos = new_coord;
                self.last_dir = new_dir;
                self.remaining -= 1;
            }
        }
        true
    }

    pub fn backtrack_and_step_into_alternate(&mut self) -> bool {
        let (remaining_tile_count, alt_direction) = self.alternate_paths.pop().unwrap();
        while self.remaining < remaining_tile_count {
            let (previous_coord, previous_last_dir) = self.path.pop().unwrap();
            self.pos = previous_coord;
            self.last_dir = previous_last_dir;
            self.remaining += 1;
            self.clear_curr_tile();
        }
        let new_char = char_from_dirs(&-self.last_dir, &alt_direction);
        let new_coord = self.pos.direction(alt_direction);
        self.set_curr_tile(new_char);
        self.path.push((self.pos, self.last_dir));
        self.pos = new_coord;
        self.last_dir = alt_direction;
        self.remaining -= 1;
        false
    }

    pub fn walk_until_end(&mut self) {
        while self.remaining > 0 {
            while self.walk() {}
            if self.remaining == 0 {
                return;
            }
            while !self.backtrack_and_step_into_alternate() {}
        }
    }

    pub fn get_tile(&mut self, coord: &Coord) -> char {
        self.visited[coord.y][coord.x].unwrap_or(self.grid.map[coord.y][coord.x])
    }

    pub fn get_curr_tile(&mut self) -> char {
        self.get_tile(&self.pos.to_owned())
    }

    pub fn set_tile(&mut self, coord: &Coord, value: char) {
        self.visited[coord.y][coord.x] = Some(value);
    }

    pub fn set_tile_from_grid(&mut self, coord: &Coord) {
        let tile_value = self.get_tile(coord);
        self.set_tile(coord, tile_value);
    }

    pub fn set_curr_tile(&mut self, value: char) {
        self.set_tile(&self.pos.to_owned(), value);
    }

    pub fn set_curr_tile_from_grid(&mut self) {
        let tile_value = self.get_curr_tile();
        self.set_curr_tile(tile_value);
    }

    pub fn clear_tile(&mut self, coord: &Coord) {
        self.visited[coord.y][coord.x] = None;
    }

    pub fn clear_curr_tile(&mut self) {
        let curr_pos = self.pos.to_owned();
        self.clear_tile(&curr_pos);
    }

    // fn directions_that_would_work(&self, dirs: &[Direction]) -> Vec<Direction> {
    //     let mut possible_coords_with_dir: Vec<(Coord, Direction)> = Vec::new();
    //     for &dir in dirs {
    //         if let Some(coord) = self.pos.checked_direction(dir, self.grid.size) {
    //             possible_coords_with_dir.push((coord, dir));
    //         }
    //     }
    //     possible_coords_with_dir.iter().filter_map(|(c, d)| {
    //         let viable_dirs = Direction::options(&self.grid.map[c.y][c.x]);
    //         None
    //     });
    //     vec![]
    // }

    // fn blocked_itself(&self, coord: Coord) -> bool {
    //     use Direction::*;
    //     let directions = vec![North, East, South, West]
    //         .into_iter()
    //         .filter(|&d| d != -self.last_dir)
    //         .map(|d| {
    //             coord
    //                 .checked_direction(d, self.grid.size)
    //                 .map(|c| !self.visited[c.y][c.x])
    //                 .unwrap_or(false)
    //         })
    //         .collect::<Vec<bool>>();
    //     false
    // }
}

// fn is_grouped(v: &[bool]) -> bool {
//     let n = v.len();
//     (0..n).filter(|&i| v[i] != v[(i + 1) % n]).count() <= 2
// }

#[cfg(test)]
mod tests {}
