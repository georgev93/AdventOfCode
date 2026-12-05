#![feature(ascii_char)]

mod barcodes;

pub mod file_parser;
use crate::file_parser::FileParser;
use barcodes::min_to_fix_barcode;

pub fn solve_pt1(input_file: &str) -> u64 {
    let mut output = 0;
    for line in input_file.lines() {
        output += min_to_fix_barcode(line);
    }
    output
}

pub fn solve_pt2(input_file: &str) -> u64 {
    min_to_fix_barcode(input_file.replace("\n", ""))
}

pub fn solve(input_file: &str) -> (u64, u64) {
    (solve_pt1(input_file), solve_pt2(input_file))
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE_PT1: u64 = 16;
    const ACTUAL_PT1: u64 = 7920;
    const ACTUAL_PT2: u64 = 1912;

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

    #[test]
    fn example_pt1() {
        let my_file = FileParser::new("data/example.txt");
        assert_eq!(solve_pt1(my_file.get_str()), EXAMPLE_PT1);
    }

    #[test]
    fn example_pt2() {
        let my_file = FileParser::new("data/example.txt");
        assert_eq!(solve_pt1(my_file.get_str()), EXAMPLE_PT1);
    }
}
