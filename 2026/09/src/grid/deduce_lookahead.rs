use crate::coord::Coord;
use crate::direction::Direction;
use crate::grid::tile::{char_from_dirs, dirs_from_char, is_valid_direction_for_char};
use crate::grid::{Grid, loop_walker::loop_count};

impl Grid {
    pub fn get_possible_chars(&mut self, coord: Coord) -> Vec<(char, [Direction; 2])> {
        let Some(direction_possibilities) = self.get_possibilities(coord) else {
            return vec![];
        };
        if let Some(c) = direction_possibilities.get_char_opt() {
            let directions = dirs_from_char(c);
            let dir1 = directions[0];
            let dir2 = directions[1];
            return vec![(c, [dir1, dir2])];
        }
        let direction_possibilities = direction_possibilities.possible_directions();

        let mut output = vec![];
        for (dir1_idx, dir1) in direction_possibilities.iter().enumerate() {
            for dir2 in direction_possibilities.iter().skip(dir1_idx + 1) {
                output.push((
                    char_from_dirs(dir1, dir2),
                    [dir1.to_owned(), dir2.to_owned()],
                ));
            }
        }
        output
    }

    pub fn deduce_lookahead(&mut self, coord: Coord, pair_dir: Direction) -> bool {
        let Some(other_coord) = coord.checked_direction(pair_dir, self.size - 1) else {
            return false;
        };
        let this_char_possibilities = self.get_possible_chars(coord);
        let other_char_possibilities = self.get_possible_chars(other_coord);
        if this_char_possibilities.len() != 2 || other_char_possibilities.len() != 2 {
            return false;
        }
        let mut loop_char_for_this_tile: Option<char> = None;
        let mut ret_val = false;
        for (possible_char, _) in &this_char_possibilities {
            self.set_tile(coord, *possible_char);
            let other_char_possibilities = self.get_possible_chars(other_coord);
            debug_assert_eq!(other_char_possibilities.len(), 1);
            self.set_tile(other_coord, other_char_possibilities[0].0);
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
                .find(|&(c, _)| c != loop_char)
                .unwrap();
            self.set_tile(coord, correct_char.0);
            let correct_other_char = self.get_possible_chars(other_coord).first().unwrap().0;
            self.set_tile(other_coord, correct_other_char);
            ret_val = true;
        }
        let this_coord_possible_dirs = self.get_possibilities(coord).unwrap();
        let other_coord_possible_dirs = self.get_possibilities(other_coord).unwrap();
        self.assess_if_neighbors_need_connection(coord, this_coord_possible_dirs);
        self.assess_if_neighbors_need_connection(other_coord, other_coord_possible_dirs);
        ret_val
    }
}
