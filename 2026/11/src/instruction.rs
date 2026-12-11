mod conditional;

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

impl Instruction {
    pub fn operate_on(&self, operand: &mut i64) {
        if self.conditional.evaluate_against(*operand) {
            if self.negate {
                *operand = -(*operand);
            }
            *operand += self.delta;
        }
    }
}
