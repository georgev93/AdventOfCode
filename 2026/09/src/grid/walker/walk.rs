use super::Walker;
use crate::{coord::Coord, direction::Direction};

impl Walker<'_> {
    pub fn walk(&mut self) -> bool {
        let curr_char = self.grid.map[self.pos.y][self.pos.y];
        let directions = Direction::options(self.grid.map[self.pos.y][self.pos.y]);
        if directions.len() == 2 {
            let direction = if directions[0] == -self.last_dir {
                directions[1]
            } else {
                directions[0]
            };
            let new_coord = self.pos.direction(direction);
            self.remaining -= 1;
        }
        false
    }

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
