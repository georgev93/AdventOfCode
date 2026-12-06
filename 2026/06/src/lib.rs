mod grid;

pub mod file_parser;
use crate::file_parser::FileParser;

use grid::Grid;

pub fn solve_pt1(input_file: &str) -> u64 {
    let mut grid = Grid::from(input_file);
    grid.get_middle_node() as u64
}

pub fn solve_pt2(input_file: &str) -> u64 {
    let mut grid = Grid::from(input_file);
    grid.organize_grid();
    let year = grid.organized_grid.unwrap().get_2026();
    (year.x * year.y) as u64
}

pub fn solve(input_file: &str) -> (u64, u64) {
    let mut grid = Grid::from(input_file);
    let pt1 = grid.get_middle_node() as u64;
    grid.organize_grid();
    let year = grid.organized_grid.unwrap().get_2026();
    let pt2 = (year.x * year.y) as u64;
    (pt1, pt2)
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE_PT1: u64 = 6;
    const EXAMPLE_PT2: u64 = 0;
    const ACTUAL_PT1: u64 = 1533;
    const ACTUAL_PT2: u64 = 1628;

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
