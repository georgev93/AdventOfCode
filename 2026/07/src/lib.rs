mod coord;
mod linear;
mod locations;
mod map;

pub mod file_parser;

use std::collections::VecDeque;

use rustc_hash::FxHashSet;

use crate::linear::equation::Equation;
use crate::linear::equation_collection::EquationCollection;
use crate::locations::{Relation, RelationID};
use crate::map::Map;

pub fn solve_pt1(input_file: &str) -> String {
    let mut map = Map::default();
    for line in input_file.lines() {
        map.push(line.into());
    }
    let output = map.resolve_and_get("SHOVEL", vec![]).unwrap();
    format!("{},{}", output.x, output.y)
}

pub fn solve_pt2(input_file: &str) -> String {
    let equations = input_file
        .lines()
        .map(Relation::from)
        .map(Equation::from)
        .collect::<Vec<Equation>>();
    let mut eq_collection = EquationCollection::from(equations.as_slice());
    eq_collection.gaussian_elimination();
    let values = eq_collection.perform_back_substitution();
    values
        .iter()
        .find(|(name, _)| name == "X")
        .map(|(_, v)| format!("{},{}", v.x, v.y))
        .unwrap()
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
    involved_equations.into_iter().collect::<Vec<Equation>>()
}

pub fn solve(input_file: &str) -> (String, String) {
    let equations = input_file
        .lines()
        .map(Relation::from)
        .map(Equation::from)
        .collect::<Vec<Equation>>();
    let mut eq_collection = EquationCollection::from(equations.as_slice());
    eq_collection.gaussian_elimination();
    let values = eq_collection.perform_back_substitution();
    let pt1 = values
        .iter()
        .find(|(name, _)| name == "SHOVEL")
        .map(|(_, v)| format!("{},{}", v.x, v.y))
        .unwrap();
    let pt2 = values
        .iter()
        .find(|(name, _)| name == "X")
        .map(|(_, v)| format!("{},{}", v.x, v.y))
        .unwrap();
    (pt1, pt2)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::file_parser::FileParser;

    const EXAMPLE_PT1: &str = "10185,13797";
    const ACTUAL_PT1: &str = "19379,10762";
    const ACTUAL_PT2: &str = "17818,10125";

    #[test]
    fn example_pt1() {
        let my_file = FileParser::new("data/example.txt");
        assert_eq!(solve_pt1(my_file.get_str()), EXAMPLE_PT1);
    }

    // #[test]
    // fn example_pt2() {
    //     let my_file = FileParser::new("data/example.txt");
    //     assert_eq!(solve_pt2(my_file.get_str()), EXAMPLE_PT2);
    // }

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
