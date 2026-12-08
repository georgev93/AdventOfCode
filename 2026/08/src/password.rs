use std::range::Range;

use rayon::prelude::*;

pub const PT2_ADD: usize = 100_000_000_000_000;

#[derive(Debug)]
pub struct PasswordGen {
    seed: String,
    start: u64,
    length: u64,
    password_space: String,
    growth_starting_point_counter: usize,
}

impl PasswordGen {
    pub fn new(seed: impl Into<String>, start: u64, length: u64) -> Self {
        let seed = seed.into();
        let mut password_space = String::new();
        password_space += &seed;
        Self {
            seed,
            start,
            length,
            password_space,
            growth_starting_point_counter: 0,
        }
    }

    pub fn grow_password_space(&mut self) {
        let sub_start = self.growth_starting_point_counter;
        let sub_length = self.growth_starting_point_counter + 1;
        let sub_stop = sub_start + sub_length;
        let substr = unsafe {
            self.password_space
                .get_unchecked(sub_start..sub_stop)
                .to_owned()
        };
        self.password_space += &(substr.chars().rev().collect::<String>());
        self.growth_starting_point_counter += 1;
    }

    pub fn get_password(&mut self) -> String {
        let mut password = String::with_capacity(self.length as usize);
        for i in 0..(self.length as usize) {
            password.push(self.get_password_char(self.start as usize + i - 1));
        }
        password
    }

    pub fn get_password_pt2(&mut self) -> String {
        let mut password = String::with_capacity(self.length as usize);
        let start = (self.start as usize) + PT2_ADD - 1;
        let end = start + self.length as usize;
        let indicies: Vec<usize> = (start..end).collect();
        let chars: Vec<char> = indicies
            .into_par_iter()
            .map(|i| self.get_password_char(i))
            .collect();
        for c in chars {
            password.push(c);
        }
        password
    }

    pub fn get_index_from_index(&self, index: usize) -> usize {
        if index < self.seed.len() {
            return index;
        }

        let mut current_sub_num = 1; // and length of this sub
        let mut pos_at_current_sub = self.seed.len();
        while pos_at_current_sub < index {
            current_sub_num += 1;
            pos_at_current_sub += current_sub_num;
        }
        // (pos_at_current_sub - index) + sum_of_series(current_sub_num - 1)
        (pos_at_current_sub - index) + (current_sub_num - 1)
    }

    // 9 - 1
    // 10 - 3
    // 11

    pub fn get_password_char(&self, mut idx: usize) -> char {
        while idx >= self.seed.len() {
            idx = self.get_index_from_index(idx)
        }
        self.seed.chars().nth(idx).unwrap()
    }

    // pub fn get_password_pt2(&mut self) -> String {
    //     while self.password_space.len() < (self.start + self.length + 1) as usize {
    //         self.grow_password_space();
    //     }
    //     let sub_start = (self.start - 1) as usize;
    //     let sub_stop = (self.start + self.length - 1) as usize;
    //     self.password_space
    //         .get(sub_start..sub_stop)
    //         .unwrap()
    //         .to_owned()
    // }
}

fn sum_of_series(series_len: usize) -> usize {
    (series_len * series_len + series_len) / 2
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example() {
        let mut generator = PasswordGen::new("abcde", 60, 8);
        assert_eq!(generator.get_password(), "dceacbed");
    }

    #[test]
    fn example_pt2() {
        let mut generator = PasswordGen::new("abcde", 60, 8);
        let pt2 = generator.get_password_pt2();
        assert_eq!(generator.get_password_pt2(), "edebcaac");
    }

    #[test]
    fn get_idx() {
        let generator = PasswordGen::new("abcde", 60, 8);
        let in_out = [
            (0, 0),
            (1, 1),
            (2, 2),
            (3, 3),
            (4, 4),
            (5, 0),
            (6, 2),
            (7, 1),
            (8, 4),
            (9, 3),
            (10, 2),
            (11, 6),
        ];
        for (input, output) in in_out {
            assert_eq!(output, generator.get_index_from_index(input));
        }
    }

    #[test]
    fn sum_of_series_tests() {
        assert_eq!(1, sum_of_series(1));
        assert_eq!(3, sum_of_series(2));
        assert_eq!(6, sum_of_series(3));
        assert_eq!(10, sum_of_series(4));
        assert_eq!(15, sum_of_series(5));
        assert_eq!(55, sum_of_series(10));
    }
}

// 0
// 1
// 2
// 3
// 4
// 5
// 0
// 2
// 1
// 5
// 4
// 3

// 0
// 1
// 2
// 3
// 4
// 5
// 6
// 7
// 0 - 8
// 2 - 8
// 1 - 8
// 4 - 8
// 3
// 2
// 6
// 5
// 4
// 3
//
//
// Needed Lengths
// 8 +
