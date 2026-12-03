mod grid;

use std::sync::{
    Arc,
    atomic::{AtomicU64, Ordering},
};

use std::thread;

pub mod file_parser;
use crate::{file_parser::FileParser, grid::Grid};

pub fn solve_pt1(input_file: &str) -> u64 {
    let grid = Grid::from(input_file);
    grid.num_of_squares()
}

pub fn solve_pt2(input_file: &str) -> u64 {
    let grid = Grid::from(input_file);
    grid.num_of_rot_squares() + grid.num_of_squares()
}

pub fn solve(input_file: &str) -> (u64, u64) {
    let grid = Grid::from(input_file);
    let straight_squares = grid.num_of_squares();
    (
        straight_squares,
        straight_squares + grid.num_of_rot_squares(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    const ACTUAL_PT1: u64 = 316;
    const ACTUAL_PT2: u64 = 1273;

    #[test]
    fn example_pt1_1() {
        assert_eq!(
            solve_pt1(
                r"#...#
.....
.....
.....
#...#"
            ),
            1
        );
    }

    #[test]
    fn example_pt1_2() {
        assert_eq!(
            solve_pt1(
                r".#..#
.....
.....
.#..#
....."
            ),
            1
        );
    }

    #[test]
    fn example_pt1_3() {
        assert_eq!(
            solve_pt1(
                r".....
.....
.##..
.##..
....."
            ),
            1
        );
    }

    #[test]
    fn example_pt1_4() {
        assert_eq!(
            solve_pt1(
                r"#.###
.##.#
##.##
.#.#.
.##.#"
            ),
            1
        );
    }

    fn example_pt1_5() {
        assert_eq!(
            solve_pt1(
                r"#..#
.##.
.##.
#..#"
            ),
            2
        );
    }

    fn example_pt1_6() {
        assert_eq!(
            solve_pt1(
                r"#...#
.....
..#.#
.....
#.#.#"
            ),
            2
        );
    }

    fn example_pt1_7() {
        assert_eq!(
            solve_pt1(
                r"#...#..
.......
..#...#
.......
#...#..
.......
..#...#"
            ),
            2
        );
    }

    fn example_pt1_8() {
        assert_eq!(
            solve_pt1(
                r".##..
.##.#
.....
#.##.
..##."
            ),
            2
        );
    }

    fn example_pt1_9() {
        assert_eq!(
            solve_pt1(
                r"#.#.#
.....
#.#.#
.....
#.#.#"
            ),
            5
        );
    }

    fn example_pt1_10() {
        assert_eq!(
            solve_pt1(
                r"#####
#####
#####
#####
#####"
            ),
            30
        );
    }

    fn example_pt2_1() {
        assert_eq!(
            solve_pt2(
                r"#...#
.....
.....
.....
#...#"
            ),
            1
        );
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
