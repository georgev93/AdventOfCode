mod solver;

use std::sync::{
    Arc,
    atomic::{AtomicU64, Ordering},
};

use std::thread;

pub mod file_parser;
use crate::{
    file_parser::{FileParser, str_to_u32},
    solver::{IDs, solver},
};

pub fn solve_pt1(input_file: &str) -> u64 {
    let mut solver = IDs::default();
    for line in input_file.as_bytes().split(|&c| c == b'\n') {
        solver.load(str_to_u32(line) as u64);
    }
    solver.sort();
    solver.get_highest_mult()
}

pub fn solve_pt2(input_file: &str) -> u64 {
    let mut solver = IDs::default();
    for line in input_file.as_bytes().split(|&c| c == b'\n') {
        solver.load(str_to_u32(line) as u64);
    }
    solver.sort();
    solver.get_lowest_mult()
}

pub fn str_to_u32(input: impl AsRef<[u8]>) -> u32 {
    let input = input.as_ref();
    let mut n = 0u32;
    for c in input {
        n = n * 10 + (c - b'0') as u32;
    }
    n
}

pub fn solve(input_file: &str) -> (u64, u64) {
    let mut solver = IDs::default();
    for num_str in input_file.lines() {
        solver.load(num_str.parse().unwrap());
    }
    solver.sort();
    (solver.get_highest_mult(), solver.get_lowest_mult())
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE_PT1: u64 = 186276;
    const EXAMPLE_PT2: u64 = 193050;
    const ACTUAL_PT1: u64 = 609261609;
    const ACTUAL_PT2: u64 = 136550880;

    #[test]
    fn example() {
        let my_file = FileParser::new("data/example.txt");
        let (part_1, part_2) = solve(my_file.get_str());
        assert_eq!(part_1, EXAMPLE_PT1);
        assert_eq!(part_2, EXAMPLE_PT2);
    }

    #[test]
    fn example_pts() {
        let my_file = FileParser::new("data/example.txt");
        assert_eq!(solve_pt1(my_file.get_str()), EXAMPLE_PT1);
        assert_eq!(solve_pt2(my_file.get_str()), EXAMPLE_PT2);
    }

    #[test]
    fn actual() {
        let my_file = FileParser::new("data/input.txt");
        let (part_1, part_2) = solve(my_file.get_str());
        assert_eq!(part_1, ACTUAL_PT1);
        assert_eq!(part_2, ACTUAL_PT2);
    }

    #[test]
    fn actual_pts() {
        let my_file = FileParser::new("data/input.txt");
        assert_eq!(solve_pt1(my_file.get_str()), ACTUAL_PT1);
        assert_eq!(solve_pt2(my_file.get_str()), ACTUAL_PT2);
    }
}
