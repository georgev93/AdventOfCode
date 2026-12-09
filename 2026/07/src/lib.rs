mod coord;
mod linear;
mod locations;
mod map;

pub mod file_parser;

use crate::file_parser::FileParser;
use crate::locations::Relation;
use crate::map::{Map, Usefulness};

pub fn solve_pt1(input_file: &str) -> u64 {
    let mut map = Map::default();
    for line in input_file.lines() {
        map.push(line.into());
    }
    let output = map.resolve_and_get("SHOVEL", vec![]);
    1
}

pub fn solve_pt2(input_file: &str) -> u64 {
    // let mut map = Map::default();
    // let mut relations: Vec<Relation> = input_file.lines().map(|l| l.into()).collect::<Vec<_>>();
    // for relation in &relations {
    //     map.push(relation.clone());
    // }
    // dbg!(map.resolve_and_get_or_rules("FDSR", vec![]));
    // let mut resolved_last = 0;
    // for _ in 0..10 {
    //     'without_replacement: loop {
    //         // println!("Iteration: {i}");
    //         let resolved = map.resolve_all();
    //         if resolved == resolved_last {
    //             break 'without_replacement;
    //         }
    //         resolved_last = resolved;
    //         let mut relations_to_remove = vec![];
    //         for (idx, relation) in relations.iter().enumerate() {
    //             if matches!(map.push_if_helpful(relation.clone()), Usefulness::FullyUsed) {
    //                 relations_to_remove.push(idx);
    //             }
    //         }
    //         for rel_rm in relations_to_remove.into_iter().rev() {
    //             relations.remove(rel_rm);
    //         }
    //     }
    //     if relations
    //         .iter()
    //         .flat_map(|r| {
    //             let mut possibilities = vec![r.clone()];
    //             possibilities.extend(r.get_alternates());
    //             possibilities
    //         })
    //         .map(|r| map.push_stronger_alternate(r))
    //         .all(|res| !res)
    //     {
    //         // map.find_actual_x();
    //         return 0;
    //         // panic!("No stronger alternatives were pushed");
    //     }
    //     // for relation in &relations {
    //     //     map.push_stronger_alternate(relation.clone());
    //     // }
    // }
    // let mut rules = map.resolve_and_get_or_rules("FDSR", vec![]).unwrap();
    // rules.sort();
    // rules.dedup();
    // let mut ids = rules.iter().flat_map(|r| r.used_ids()).collect::<Vec<_>>();
    // ids.sort();
    // ids.dedup();
    // dbg!(ids.len());
    // dbg!(rules.len());
    // dbg!(rules);
    1
}

pub fn solve(input_file: &str) -> (u64, u64) {
    (0, 0)
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE_PT1: u64 = 1;
    const EXAMPLE_PT2: u64 = 1;
    const ACTUAL_PT1: u64 = 1;
    const ACTUAL_PT2: u64 = 1;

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
