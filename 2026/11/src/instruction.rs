mod conditional;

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

    pub fn split_at_conditional(&self) -> Vec<Self> {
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
