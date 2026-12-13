mod coord;
mod linear;
mod locations;
mod map;

pub mod file_parser;

use std::collections::VecDeque;

use rustc_hash::FxHashSet;

use crate::file_parser::FileParser;
use crate::linear::equation::Equation;
use crate::linear::equation_collection::EquationCollection;
use crate::locations::{Relation, RelationID};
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
    // let equations = get_equations_related_to(input_file, "X");
    // let mut variables = FxHashSet::<RelationID>::default();
    // for equation in &equations {
    //     for id in equation.get_related_variables() {
    //         variables.insert(id);
    //     }
    // }
    // dbg!(&variables.len());
    let mut equations = FxHashSet::<Equation>::default();

    for line in input_file.lines() {
        equations.insert(Relation::from(line).into());
    }

    // let mut map = Map::default();
    // for line in input_file.lines() {
    //     map.push(line.into());
    // }
    // map.resolve_all();
    // for equation in map.get_equations() {
    //     equations.insert(equation);
    // }

    let involved_equations = get_equations_related_to(&equations, "X");
    let mut eq_collection = EquationCollection::from(involved_equations.as_slice());
    eq_collection.gaussian_elimination();
    dbg!(&eq_collection.matrix[0]);
    // dbg!(eq_collection);

    // dbg!(equations.len());
    // for thing in &hashset {
    //     if thing.uses_variable("SHOVEL") {
    //         dbg!(thing);
    //     }
    // }
    2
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
}

pub fn get_equations_related_to(
    equations: &FxHashSet<Equation>,
    id: impl AsRef<str>,
) -> Vec<Equation> {
    let mut involved_equations = FxHashSet::<Equation>::default();
    let mut involved_variables = FxHashSet::<RelationID>::default();
    let mut get_equation_queue = VecDeque::<RelationID>::from([id.as_ref().into()]);
    while !get_equation_queue.is_empty() {
        let curr_id = get_equation_queue.pop_front().unwrap();
        if involved_variables.replace(curr_id.clone()).is_some() {
            continue;
        }
        for equation in equations {
            if equation.uses_variable(&curr_id) {
                get_equation_queue.extend(equation.get_related_variables());
                involved_equations.insert(equation.to_owned());
            }
        }
    }
    dbg!(involved_variables.len());
    involved_equations.into_iter().collect::<Vec<Equation>>()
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

    #[test]
    fn example_pt1() {
        let my_file = FileParser::new("data/example.txt");
        assert_eq!(solve_pt1(my_file.get_str()), EXAMPLE_PT1);
    }

    #[test]
    fn example_pt2() {
        let my_file = FileParser::new("data/example.txt");
        assert_eq!(solve_pt2(my_file.get_str()), EXAMPLE_PT2);
    }

    #[test]
    fn actual_pt1() {
        let my_file = FileParser::new("data/input.txt");
        assert_eq!(solve_pt1(my_file.get_str()), ACTUAL_PT1);
    }

    #[test]
    fn actual_pt2() {
        let my_file = FileParser::new("data/input.txt");
        assert_eq!(solve_pt2(my_file.get_str()), ACTUAL_PT2);
    }
}
