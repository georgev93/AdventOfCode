mod instruction;

pub mod file_parser;
use crate::instruction::conditional::simplify_conditional_vec;
use crate::{
    file_parser::FileParser,
    instruction::{Conditional, Instruction},
};

pub fn solve_pt1(input_file: &str) -> u64 {
    let instructions = input_file
        .trim_ascii()
        .lines()
        .map(Instruction::from)
        .collect::<Vec<Instruction>>();
    let mut result = 2026;
    for instruction in instructions {
        instruction.operate_on(&mut result);
    }
    result as u64
}

pub fn solve_pt2(input_file: &str) -> u64 {
    let instructions = input_file
        .trim_ascii()
        .lines()
        .map(Instruction::from)
        .collect::<Vec<Instruction>>();

    let reversed_instructions = instructions.into_iter().rev().collect::<Vec<Instruction>>();
    let mut overall_conditions: Vec<Conditional> = vec![2026.into()];
    for (idx, instruction) in reversed_instructions.iter().enumerate() {
        let conditions_at_this_stage = instruction.reverse_instruction(&overall_conditions);
        overall_conditions = simplify_conditional_vec(conditions_at_this_stage);
    }
    let mut count = 0;
    for condition in overall_conditions {
        count += std::ops::Range::from(condition).count();
    }
    count as u64
}

pub fn solve(input_file: &str) -> (u64, u64) {
    let instructions = input_file
        .trim_ascii()
        .lines()
        .map(Instruction::from)
        .collect::<Vec<Instruction>>();
    let mut result = 2026;
    for instruction in &instructions {
        instruction.operate_on(&mut result);
    }
    let pt1 = result as u64;

    let reversed_instructions = instructions.into_iter().rev().collect::<Vec<Instruction>>();
    let mut overall_conditions: Vec<Conditional> = vec![2026.into()];
    for (idx, instruction) in reversed_instructions.iter().enumerate() {
        let conditions_at_this_stage = instruction.reverse_instruction(&overall_conditions);
        overall_conditions = simplify_conditional_vec(conditions_at_this_stage);
    }
    let mut count = 0;
    for condition in overall_conditions {
        count += std::ops::Range::from(condition).count();
    }
    let pt2 = count as u64;
    (pt1, pt2)
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE_PT1: u64 = 3545;
    const EXAMPLE_PT2: u64 = 40;
    const ACTUAL_PT1: u64 = 136497791;
    const ACTUAL_PT2: u64 = 196886279602930;

    #[test]
    fn example() {
        let my_file = FileParser::new("data/example.txt");
        let (part_1, part_2) = solve(my_file.get_str());
        assert_eq!(part_1, EXAMPLE_PT1);
        assert_eq!(part_2, EXAMPLE_PT2);
    }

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
