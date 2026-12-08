use std::{ops::Div, range::Range};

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
        // let chars: Vec<char> = indicies
        //     .into_par_iter()
        //     .map(|i| self.get_password_char(i))
        //     .collect();

        let chars: Vec<char> = indicies
            .into_iter()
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

        // let mut current_sub_num = 1; // and length of this sub
        // let mut pos_at_current_sub = self.seed.len();
        // while pos_at_current_sub < index {
        //     current_sub_num += 1;
        //     pos_at_current_sub += current_sub_num;
        // }
        // (pos_at_current_sub - index) + (current_sub_num - 1)

        let curr_series = inverse_triangle(index - self.seed.len()) + 1;
        let current_sub_pos = self.seed.len() + sum_of_series(curr_series) - 1;
        let pos_at_current_sub = current_sub_pos - index;
        pos_at_current_sub + curr_series - 1

        // let root = inverse_triangle(index );
        // 2 * root - (index - sum_of_series(root))
    }

    pub fn get_password_char(&self, mut idx: usize) -> char {
        while idx >= self.seed.len() {
            idx = self.get_index_from_index(idx)
        }
        self.seed.chars().nth(idx).unwrap()
    }
}

fn sum_of_series(series_len: usize) -> usize {
    // 0.5*series_len^2 + 0.5*series_len
    // 0.5x^2 + 0.5x + 0 = y
    // a = 0.5, b=0.5, c = 0
    // -0.5 +/- 0.5
    (series_len * series_len + series_len) / 2
}

fn inverse_triangle(input: usize) -> usize {
    // let c = -(input as f64);
    // let a: f64 = 0.5;
    // let b: f64 = 0.5;
    //
    // // dbg!(((b * b - 4.0 * a * c).sqrt() - b) / (2.0 * a));
    // // dbg!(((b * b - 4.0 * a * c).sqrt() + b) / (2.0 * a));
    // let output1 = ((b * b - 4.0 * a * c).sqrt() - b) / (2.0 * a);
    // let output2 = ((b * b - 4.0 * a * c).sqrt() + b) / (2.0 * a);
    // let output = (output1 + output2) / 2.0;
    // output1.floor() as usize
    ((1 + 8 * input).isqrt() - 1) / 2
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
        assert_eq!(66, sum_of_series(11));
    }

    #[test]
    fn inv_triangle_test() {
        assert_eq!(0, inverse_triangle(0));
        assert_eq!(1, inverse_triangle(1));
        assert_eq!(1, inverse_triangle(2));
        assert_eq!(2, inverse_triangle(3));
        assert_eq!(2, inverse_triangle(4));
        assert_eq!(2, inverse_triangle(5));
        assert_eq!(3, inverse_triangle(6));
        assert_eq!(10, inverse_triangle(55));
        assert_eq!(10, inverse_triangle(60));
        assert_eq!(10, inverse_triangle(65));
        assert_eq!(11, inverse_triangle(66));
    }

    #[test]
    fn dist_from_end_of_sub() {
        // 0 1 2 3 4 5 6 7 8 9 10 11 12
        // 0 1 2 0 2 1 4 3 2 6  5  4  3
        let tests = [
            (3, 1, 3, 0, 0),
            (4, 2, 5, 1, 2),
            (5, 2, 5, 0, 1),
            (6, 3, 8, 2, 4),
            (7, 3, 8, 1, 3),
            (8, 3, 8, 0, 2),
            (9, 4, 12, 3, 6),
            (10, 4, 12, 2, 5),
        ];
        for (input, curr_series, current_sub_pos, pos_at_current_sub, idx) in tests {
            assert_eq!(curr_series, inverse_triangle(input - 3) + 1);
            assert_eq!(current_sub_pos, 3 + sum_of_series(curr_series) - 1);
            assert_eq!(pos_at_current_sub, current_sub_pos - input);
            assert_eq!(idx, pos_at_current_sub + curr_series - 1);
        }
    }
}
