pub mod conditional;

use std::ops::Neg;

pub use conditional::Conditional;

#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub struct Instruction {
    delta: i64,
    negate: bool,
    conditional: Conditional,
}

impl<T: AsRef<str>> From<T> for Instruction {
    fn from(value: T) -> Self {
        let value = value.as_ref().trim_ascii();
        let words = value.split(' ').skip(2).collect::<Vec<&str>>();

        let (negate, delta) = match (words[0] == "acc", words[1] == "+") {
            (true, true) => (false, words[2].parse::<i64>().unwrap()),
            (true, false) => (false, -(words[2].parse::<i64>().unwrap())),
            (false, true) => (false, words[0].parse::<i64>().unwrap()),
            (false, false) => (true, words[0].parse::<i64>().unwrap()),
        };
        let conditional;
        if words.len() == 3 {
            conditional = Conditional::Unconditional;
        } else {
            let conditional_value = words[6].parse::<i64>().unwrap();
            if words[5] == "<" {
                conditional = Conditional::LessThan(conditional_value);
            } else {
                conditional = Conditional::GreaterThan(conditional_value);
            }
        }
        Self {
            delta,
            negate,
            conditional,
        }
    }
}

impl Neg for Instruction {
    type Output = Self;
    fn neg(self) -> Self::Output {
        if self.negate {
            Self {
                delta: self.delta,
                negate: true,
                conditional: self.conditional,
            }
        } else {
            Self {
                delta: -self.delta,
                negate: false,
                conditional: self.conditional,
            }
        }
    }
}

impl Instruction {
    pub fn operate_on(&self, operand: &mut i64) {
        if self.conditional.evaluate_against(*operand) {
            if self.negate {
                *operand = -(*operand);
            }
            *operand += self.delta;
        }
    }

    pub fn reverse_instruction(&self, input_conditions: &[Conditional]) -> Vec<Conditional> {
        let mut output = vec![];
        for in_condition in input_conditions {
            for instruction in self.split_into_possibilities() {
                let mut in_condition = in_condition.to_owned();
                in_condition -= instruction.delta;
                if instruction.negate {
                    in_condition *= -1i64;
                }
                output.extend(in_condition + instruction.conditional);
            }
        }
        output
    }

    // pub fn get_possible_inputs(&self, input_conditions: &[Conditional]) -> Vec<Conditional> {
    //     let mut possibilities = Vec::new();
    //     for possibility in self.split_at_conditional() {
    //         let mut new_conditions = vec![];
    //         for &condition in &input_conditions {
    //             new_conditions.extend(condition + possibility.conditional.to_owned());
    //         }
    //         if new_conditions.is_empty() {
    //             continue;
    //         }
    //         possibilities.extend(possibility.get_possible_inputs(input_num, new_conditions));
    //     }
    //
    //     possibilities
    // }

    pub fn split_into_possibilities(&self) -> Vec<Self> {
        let neg_conditional = -self.conditional;
        if neg_conditional == self.conditional {
            vec![self.to_owned()]
        } else {
            vec![
                self.to_owned(),
                Instruction {
                    delta: 0,
                    negate: false,
                    conditional: neg_conditional,
                },
            ]
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::ops::Range;

    macro_rules! range_from_i64 {
        ($input:expr) => {
            ($input)..($input + 1)
        };
    }

    #[test]
    fn test_reverse_operation_from_ex() {
        let instruction: Instruction = "acc = acc + -359".into();
        assert_eq!(
            std::ops::Range::from(instruction.reverse_instruction(&[2026.into()])[0]),
            range_from_i64!(2385)
        );

        let instruction: Instruction = "acc = 4769 - acc if acc < 2385".into();
        assert_eq!(
            instruction
                .reverse_instruction(&[2385.into()])
                .iter()
                .map(|&cond| std::ops::Range::from(cond))
                .collect::<Vec<_>>(),
            vec![range_from_i64!(2384), range_from_i64!(2385)]
        );

        let instruction: Instruction = "acc = acc + -1 if acc < 2384".into();
        assert_eq!(
            instruction
                .reverse_instruction(&[2384.into(), 2385.into()])
                .iter()
                .map(|&cond| std::ops::Range::from(cond))
                .collect::<Vec<_>>(),
            vec![range_from_i64!(2384), range_from_i64!(2385)]
        );

        let instruction: Instruction = "acc = 4765 - acc if acc < 2382".into();
        assert_eq!(
            instruction
                .reverse_instruction(&[2384.into(), 2385.into()])
                .iter()
                .map(|&cond| std::ops::Range::from(cond))
                .collect::<Vec<_>>(),
            vec![
                range_from_i64!(2381),
                range_from_i64!(2384),
                range_from_i64!(2380),
                range_from_i64!(2385),
            ]
        );
    }
}
