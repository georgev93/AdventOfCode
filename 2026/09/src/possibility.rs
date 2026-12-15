use crate::{direction::Direction, grid::tile::char_from_dirs};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Possibility {
    Must,
    Maybe,
    No,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Possibilities {
    pub n: Possibility,
    pub e: Possibility,
    pub s: Possibility,
    pub w: Possibility,
}

impl Possibilities {
    pub fn connection_needed(&self) -> bool {
        let mut must = 0;
        let mut no = 0;
        let dirs = [&self.n, &self.e, &self.s, &self.w];
        for dir in dirs {
            match dir {
                Possibility::No => no += 1,
                Possibility::Must => must += 1,
                Possibility::Maybe => {}
            }
        }
        must > 0 || no == 2
    }

    pub fn possible_directions(&self) -> Vec<Direction> {
        let mut ret_val = Vec::new();
        if self.n != Possibility::No {
            ret_val.push(Direction::North);
        }
        if self.e != Possibility::No {
            ret_val.push(Direction::East);
        }
        if self.s != Possibility::No {
            ret_val.push(Direction::South);
        }
        if self.w != Possibility::No {
            ret_val.push(Direction::West);
        }
        ret_val
    }

    pub fn possible_chars_with_dirs(&self, input_dir: Direction) -> Vec<(char, Direction)> {
        let possible_dirs = self.possible_directions();
        debug_assert!(possible_dirs.contains(&input_dir));
        let possible_output_dirs = possible_dirs
            .into_iter()
            .filter(|dir| dir != &-input_dir)
            .collect::<Vec<_>>();
        let mut char_dir_combos = vec![];
        for dir in possible_output_dirs {
            char_dir_combos.push((char_from_dirs(&dir, &-input_dir), dir));
        }
        char_dir_combos
    }

    pub fn get_char_opt(&self) -> Option<char> {
        use Possibility::*;
        let possibility_tuple = (self.n, self.e, self.s, self.w);
        match possibility_tuple {
            (Must, Must, _, _) | (_, _, No, No) => Some('L'),
            (Must, _, Must, _) | (_, No, _, No) => Some('|'),
            (Must, _, _, Must) | (_, No, No, _) => Some('J'),
            (_, Must, Must, _) | (No, _, _, No) => Some('F'),
            (_, Must, _, Must) | (No, _, No, _) => Some('-'),
            (_, _, Must, Must) | (No, No, _, _) => Some('7'),
            (_, _, _, _) => None,
        }
    }
}
