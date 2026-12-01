use std::sync::{
    Arc,
    atomic::{AtomicU64, Ordering},
};

use std::thread;

pub mod file_parser;
use crate::file_parser::FileParser;

pub fn solve_pt1(input_file: &str) -> u64 {
    let mut counts = [0u8; 1000];
    let mut highest = (0, 0);
    let mut second_highest = (0, 0);
    let mut third_highest = (0, 0);
    for line in input_file.lines() {
        let num: usize = line.parse().unwrap();
        counts[num] += 1;
        let curr_num_count = counts[num];
        if counts[num] > third_highest.1
            && highest.0 != num
            && second_highest.0 != num
            && third_highest.0 != num
        {
            third_highest.1 = counts[num];
            third_highest.0 = num;
        }
        if third_highest.1 > second_highest.1 {
            std::mem::swap(&mut second_highest, &mut third_highest);
        }
        if second_highest.1 > highest.1 {
            std::mem::swap(&mut highest, &mut second_highest);
        }
    }
    dbg!(&highest);
    dbg!(&second_highest);
    dbg!(&third_highest);
    (highest.0 * second_highest.0 * third_highest.0) as u64
}

pub fn solve_pt2(input_file: &str) -> u64 {
    0
}

pub fn solve(input_file: &str) -> (u64, u64) {
    (0, 0)
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE_PT1: u64 = 186276;
    const EXAMPLE_PT2: u64 = 0;
    const ACTUAL_PT1: u64 = 609261609;
    const ACTUAL_PT2: u64 = 0;

    // #[test]
    // fn example() {
    //     let my_file = FileParser::new("data/example.txt");
    //     let (part_1, part_2) = solve(my_file.get_str());
    //     assert_eq!(part_1, EXAMPLE_PT1);
    //     assert_eq!(part_2, EXAMPLE_PT2);
    // }

    #[test]
    fn example_pts() {
        let my_file = FileParser::new("data/example.txt");
        assert_eq!(solve_pt1(my_file.get_str()), EXAMPLE_PT1);
        assert_eq!(solve_pt2(my_file.get_str()), EXAMPLE_PT2);
    }

    // #[test]
    // fn actual() {
    //     let my_file = FileParser::new("data/input.txt");
    //     let (part_1, part_2) = solve(my_file.get_str());
    //     assert_eq!(part_1, ACTUAL_PT1);
    //     assert_eq!(part_2, ACTUAL_PT2);
    // }
    //
    #[test]
    fn actual_pts() {
        let my_file = FileParser::new("data/input.txt");
        assert_eq!(solve_pt1(my_file.get_str()), ACTUAL_PT1);
        assert_eq!(solve_pt2(my_file.get_str()), ACTUAL_PT2);
    }
}
