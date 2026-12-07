mod coord;
mod locations;
mod map;

pub mod file_parser;

use crate::file_parser::FileParser;
use crate::locations::Relation;
use crate::map::Map;

pub fn solve_pt1(input_file: &str) -> u64 {
    let mut map = Map::default();
    for line in input_file.lines() {
        map.push(line.into());
    }
    let output = map.resolve_and_get("SHOVEL");
    1
}

pub fn solve_pt2(input_file: &str) -> u64 {
    let mut map = Map::default();
    let relations: Vec<Relation> = input_file.lines().map(|l| l.into()).collect::<Vec<_>>();
    for relation in &relations {
        map.push(relation.clone());
    }
    let mut resolved_last = 0;
    for i in 0..2 {
        println!("Iteration: {i}");
        let resolved = map.resolve_all();
        if resolved == resolved_last {
            break;
        }
        resolved_last = resolved;
        for relation in &relations {
            map.push_if_helpful(relation.clone());
        }
    }
    // map.find_x();
    dbg!("help");
    1
}

pub fn solve(input_file: &str) -> (u64, u64) {
    (0, 0)
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE_PT1: u64 = 1;
    const EXAMPLE_PT2: u64 = 0;
    const ACTUAL_PT1: u64 = 1;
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
        // assert_eq!(solve_pt2(my_file.get_str()), EXAMPLE_PT2);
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
