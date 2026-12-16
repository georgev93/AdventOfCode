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

    pub fn as_char_vec(&self) -> Vec<char> {
        if let Some(single_char) = self.get_char_opt() {
            return vec![single_char];
        }

        let dir_possibilities = [
            (Direction::North, &self.n),
            (Direction::East, &self.e),
            (Direction::South, &self.s),
            (Direction::West, &self.w),
        ];

        if let Some(single_must_dir) = dir_possibilities
            .iter()
            .find(|(_, p)| p == &&Possibility::Must)
            .map(|&(d, _)| d)
        {
            let mut ret_vec = Vec::with_capacity(3);
            dir_possibilities.iter().for_each(|&(d, p)| {
                if p == &Possibility::Maybe {
                    ret_vec.push(char_from_dirs(&single_must_dir, &d));
                }
            });
            return ret_vec;
        }

        if dir_possibilities
            .iter()
            .find(|(_, p)| p == &&Possibility::No)
            .is_some()
        {
            return dir_possibilities
                .iter()
                .filter_map(|&(d, p)| {
                    if p == &Possibility::Maybe {
                        Some(d)
                    } else {
                        None
                    }
                })
                .collect::<Vec<_>>()
                .windows(2)
                .map(|dir_window| char_from_dirs(&dir_window[0], &dir_window[1]))
                .collect();
        }

        vec!['L', '|', '7', 'F', '-', 'J']
    }
}
