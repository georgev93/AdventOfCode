mod coord;
mod direction;
mod grid;
mod possibility;

pub mod file_parser;
use crate::grid::{Grid, Walker};

pub fn solve_pt1(input_file: &str) -> u64 {
    let mut grid = Grid::from(input_file);
    grid.deduce();
    grid.score()
}

pub fn solve_pt2(input_file: &str) -> u64 {
    let mut grid = Grid::from(input_file);
    grid.deduce();
    while grid.deduce_lookahead_all() {}
    grid.score()
    // let mut walker = Walker::from(&grid);
    // walker.walk_until_end();
    // walker.score()
}

pub fn solve(input_file: &str) -> (u64, u64) {
    (0, 0)
}

#[cfg(test)]
mod tests {
    use super::*;

    use file_parser::FileParser;

    const EXAMPLE_1_PT1: u64 = 290521;
    const EXAMPLE_3_PT1: u64 = 1853455;
    const EXAMPLE_1_PT2: u64 = 662985;
    const EXAMPLE_3_PT2: u64 = 2663193;
    const ACTUAL_PT1: u64 = 7987168531;
    const ACTUAL_PT2: u64 = 0;

    #[test]
    fn example_1_pt1() {
        let my_file = FileParser::new("data/example1.txt");
        assert_eq!(solve_pt1(my_file.get_str()), EXAMPLE_1_PT1);
    }

    #[test]
    fn example_3_pt1() {
        let my_file = FileParser::new("data/example3.txt");
        assert_eq!(solve_pt1(my_file.get_str()), EXAMPLE_3_PT1);
    }

    #[test]
    fn example_1_pt2() {
        let my_file = FileParser::new("data/example1.txt");
        assert_eq!(solve_pt2(my_file.get_str()), EXAMPLE_1_PT2);
    }

    // #[test]
    // fn example_3_pt2() {
    //     let my_file = FileParser::new("data/example3.txt");
    //     assert_eq!(solve_pt2(my_file.get_str()), EXAMPLE_3_PT2);
    // }

    // #[test]
    // fn example_3_pt2() {
    //     let my_file = FileParser::new("data/example3.txt");
    //     assert_eq!(solve_pt2(my_file.get_str()), EXAMPLE_3_PT1);
    // }

    // #[test]
    // fn actual() {
    //     let my_file = FileParser::new("data/input.txt");
    //     let (part_1, part_2) = solve(my_file.get_str());
    //     assert_eq!(part_1, ACTUAL_PT1);
    //     assert_eq!(part_2, ACTUAL_PT2);
    // }

    #[test]
    fn actual_pt1() {
        let my_file = FileParser::new("data/input.txt");
        assert_eq!(solve_pt1(my_file.get_str()), ACTUAL_PT1);
    }

    // #[test]
    // fn actual_pt2() {
    //     let my_file = FileParser::new("data/input.txt");
    //     assert_eq!(solve_pt2(my_file.get_str()), ACTUAL_PT2);
    // }
}
