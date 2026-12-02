mod color;
mod robot;

use std::sync::{
    Arc,
    atomic::{AtomicU64, Ordering},
};

use std::thread;

pub mod file_parser;
use crate::{color::optimize_program, file_parser::FileParser};
use color::{Color, parse_str};
use robot::Robot;

pub fn solve_pt1(input_file: &str) -> u64 {
    let mut robot = Robot::default();
    let colors = parse_str(input_file);
    for color in &colors {
        robot.travel(color);
    }
    robot.distance
}

pub fn solve_pt2(input_file: &str) -> u64 {
    let mut robot = Robot::default();
    let colors = parse_str(input_file);
    let colors = optimize_program(&colors);
    for color in &colors {
        robot.travel(color);
    }
    robot.distance
}

pub fn solve(input_file: &str) -> (u64, u64) {
    let mut robot1 = Robot::default();
    let mut robot2 = Robot::default();
    let colors = parse_str(input_file);
    for color in &colors {
        robot1.travel(color);
    }
    let optimized_colors = optimize_program(&colors);
    for color in &optimized_colors {
        robot2.travel(color);
    }
    (robot1.distance, robot2.distance)
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE_PT1: u64 = 11;
    const EXAMPLE_PT2: u64 = 30;
    const ACTUAL_PT1: u64 = 3415;
    const ACTUAL_PT2: u64 = 5467;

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
        // assert_eq!(solve_pt2(my_file.get_str()), EXAMPLE_PT2);
    }

    #[test]
    fn multiple_examples() {
        assert_eq!(solve_pt1("roygbv"), 11);
        assert_eq!(solve_pt1("vbgyor"), 30);
        assert_eq!(solve_pt1("vvvvvv"), 35);
        assert_eq!(solve_pt2("vrvbvg"), 33);
        assert_eq!(solve_pt2("groovyyoyo"), 55);
        assert_eq!(solve_pt2("roygbvroygbvroygbv"), 103);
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
