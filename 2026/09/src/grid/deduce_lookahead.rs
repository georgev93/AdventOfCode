use crate::coord::Coord;
use crate::direction::Direction;
use crate::grid::tile::{char_from_dirs, dirs_from_char, is_valid_direction_for_char};
use crate::grid::{Grid, loop_walker::loop_count};
use crate::possibility::Possibilities;

impl Grid {
    pub fn deduce_lookahead(&mut self, coord: Coord, pair_dir: Direction) -> bool {
        let Some(other_coord) = coord.checked_direction(pair_dir, self.size - 1) else {
            return false;
        };
        let Some(this_char_possibilities) = self.get_possibilities(coord).map(|p| p.to_char_vec())
        else {
            return false;
        };
        let Some(other_char_possibilities) =
            self.get_possibilities(other_coord).map(|p| p.to_char_vec())
        else {
            // the other tile is not '.'
            return false;
        };
        if this_char_possibilities.len() != 2 {
            return false;
        }
        let mut loop_char_for_this_tile: Option<char> = None;
        let mut ret_val = false;
        for possible_char in &this_char_possibilities {
            self.set_tile(coord, *possible_char);
            let Some(other_char) = self
                .get_possibilities(other_coord)
                .and_then(|p| p.get_char_opt())
            else {
                self.clear_tile(coord);
                continue;
            };
            self.set_tile(other_coord, other_char);
            if let Some(this_loop_count) = loop_count(self, coord) {
                if this_loop_count == self.usable_tiles {
                    return true;
                }
                if loop_count(self, other_coord).is_some() {
                    loop_char_for_this_tile = Some(*possible_char);
                    self.clear_tile(coord);
                    self.clear_tile(other_coord);
                    break;
                }
            }
            self.clear_tile(coord);
            self.clear_tile(other_coord);
        }
        if let Some(loop_char) = loop_char_for_this_tile {
            let correct_char = this_char_possibilities
                .into_iter()
                .find(|&c| c != loop_char)
                .unwrap();
            self.set_tile(coord, correct_char);

            if let Some(correct_other_char) = self
                .get_possibilities(other_coord)
                .and_then(|p| p.get_char_opt())
            {
                self.set_tile(other_coord, correct_other_char);
            }
            ret_val = true;
        }
        // let this_coord_possible_dirs = self.get_possibilities(coord).unwrap();
        // let other_coord_possible_dirs = self.get_possibilities(other_coord).unwrap();
        // self.assess_if_neighbors_need_connection(coord, this_coord_possible_dirs);
        // self.assess_if_neighbors_need_connection(other_coord, other_coord_possible_dirs);
        ret_val
    }
}
