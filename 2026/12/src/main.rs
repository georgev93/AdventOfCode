use aoc_2025_xx::{file_parser::FileParser, solve_pt1};

fn main() {
    let my_file = FileParser::new("data/input.txt");
    println!("Part 1: {}", solve_pt1(my_file.get_str()));
}
