mod input;
mod password;

use input::*;

pub mod file_parser;
use crate::{file_parser::FileParser, password::PasswordGen};

pub fn solve_pt1(input_file: &str) -> String {
    let mut generator = PasswordGen::new(PASSWORD_SEED, PASSWORD_START, PASSWORD_LENGTH);
    generator.get_password()
}

pub fn solve_pt2(input_file: &str) -> String {
    let mut generator = PasswordGen::new(PASSWORD_SEED, PASSWORD_START, PASSWORD_LENGTH);
    generator.get_password_pt2()
}

pub fn solve(input_file: &str) -> (String, String) {
    let mut generator = PasswordGen::new(PASSWORD_SEED, PASSWORD_START, PASSWORD_LENGTH);
    (generator.get_password(), generator.get_password_pt2())
}

#[cfg(test)]
mod tests {
    use super::*;

    const ACTUAL_PT1: &str = "tpnvcjwbjtbvcjtp";
    const ACTUAL_PT2: &str = "vbtjwbpnjcjwbpnv";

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
