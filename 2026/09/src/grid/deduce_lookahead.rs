use crate::coord::Coord;
use crate::direction::Direction;
use crate::grid::Grid;
use crate::grid::tile::{char_from_dirs, dirs_from_char, is_valid_direction_for_char};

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

    // pub fn deduce_lookahead(&mut self, coord: Coord) -> bool {
    //     debug_assert_eq!(self.map[coord.y][coord.x], '.');
    //     let char_possibilities = self.get_possible_chars(coord);
    //     match char_possibilities.len() {
    //         0 => false,
    //         1 => {
    //             self.evaluate_tile(coord.x, coord.y)
    //         }
    //         2 => {
    //             for (possible_char, [direction1, direction2]) in char_possibilities {
    //                 let mut temporarily_set: Vec<Coord> = vec![coord];
    //                 self.map[coord.y][coord.x] = possible_char;
    //                 if Some(other_coord) =
    //             }
    //             false
    //             // panic!("Neither possibility works!");
    //         },
    //         n => false
    //     }
    // }
}
