use std::ops::Range;
use std::ops::{Add, AddAssign, Mul, MulAssign, Neg, Sub, SubAssign};

use crate::instruction::Conditional::{GreaterThan, LessThan, Unconditional};

#[derive(Debug, Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
pub enum Conditional {
    Unconditional,
    LessThan(i64),
    GreaterThan(i64),
    Between(i64, i64),
    NotBetween(i64, i64),
}

impl Conditional {
    pub fn get_condition(&self) -> Box<dyn Fn(i64) -> bool + '_> {
        match self {
            Self::Unconditional => Box::new(|_| true),
            Self::LessThan(lt) => Box::new(move |x| x < *lt),
            Self::GreaterThan(gt) => Box::new(move |x| x > *gt),
            Self::Between(low, high) => Box::new(move |x| x > *low && x < *high),
            Self::NotBetween(low, high) => Box::new(move |x| x <= *low || x >= *high),
        }
    }

    pub fn evaluate_against(&self, x: i64) -> bool {
        match self {
            Self::Unconditional => true,
            Self::LessThan(lt) => x < *lt,
            Self::GreaterThan(gt) => x > *gt,
            Self::Between(low, high) => x > *low && x < *high,
            Self::NotBetween(low, high) => x <= *low || x >= *high,
        }
    }

    pub fn try_join(&self, other: &Self) -> Option<Self> {
        match (self, other) {
            (Self::Between(a_low, a_high), Self::Between(b_low, b_high)) => {
                let lower_high = a_high.min(b_high);
                let higher_low = a_low.max(b_low);
                if lower_high > higher_low {
                    Some(Self::Between(
                        a_low.min(b_low).to_owned(),
                        a_high.max(b_high).to_owned(),
                    ))
                } else {
                    None
                }
            }
            (_, _) => None,
        }
    }
}

pub fn simplify_conditional_vec(mut input_vec: Vec<Conditional>) -> Vec<Conditional> {
    if input_vec.len() < 2 {
        return input_vec;
    }
    let mut count = 0;
    while input_vec.len() != count {
        count = input_vec.len();
        input_vec.sort();
        let consolidated_vec = input_vec
            .windows(2)
            .rev()
            .flat_map(|window| {
                let a = window[0];
                let b = window[1];
                let Some(combined_conditional) = a.try_join(&b) else {
                    return vec![b];
                };
                vec![combined_conditional]
            })
            .collect::<Vec<Conditional>>();
        dbg!(&consolidated_vec);
        input_vec = consolidated_vec;
    }
    input_vec
}

impl From<&str> for Conditional {
    fn from(value: &str) -> Self {
        let value_string = value
            .chars()
            .filter(|c| !c.is_whitespace())
            .collect::<Vec<char>>();
        if value_string[0] == '<' {
            return Self::LessThan(
                value_string[1..]
                    .iter()
                    .collect::<String>()
                    .parse::<i64>()
                    .unwrap(),
            );
        }
        if value_string[0] == '>' {
            return Self::GreaterThan(
                value_string[1..]
                    .iter()
                    .collect::<String>()
                    .parse::<i64>()
                    .unwrap(),
            );
        }
        if value_string.contains(&'-') {
            let value_string = value_string.iter().collect::<String>();
            let (rhs, lhs) = value_string.split_once('-').unwrap();
            return Self::Between(lhs.parse().unwrap(), rhs.parse().unwrap());
        }
        if value_string.is_empty() {
            return Self::Unconditional;
        }
        panic!("Conditional Parsing Error");
    }
}

impl Neg for Conditional {
    type Output = Self;
    fn neg(self) -> Self::Output {
        match self {
            Self::Unconditional => Self::Unconditional,
            Self::LessThan(x) => Self::GreaterThan(x - 1),
            Self::GreaterThan(x) => Self::LessThan(x + 1),
            // Between 2-5 is 3,4 --- Not Between 2,5 is anything but 3,4
            Self::Between(low, high) => Self::NotBetween(low, high),
            Self::NotBetween(low, high) => Self::Between(low, high),
        }
    }
}

impl Add<i64> for Conditional {
    type Output = Conditional;
    fn add(self, rhs: i64) -> Self::Output {
        match self {
            Self::Unconditional => Self::Unconditional,
            Self::LessThan(x) => Self::LessThan(x + rhs),
            Self::GreaterThan(x) => Self::GreaterThan(x + rhs),
            Self::Between(low, high) => Self::Between(low + rhs, high + rhs),
            Self::NotBetween(low, high) => Self::NotBetween(low + rhs, high + rhs),
        }
    }
}

impl Sub<i64> for Conditional {
    type Output = Conditional;
    fn sub(self, rhs: i64) -> Self::Output {
        self + -(rhs)
    }
}

impl SubAssign<i64> for Conditional {
    fn sub_assign(&mut self, rhs: i64) {
        *self = *self - rhs
    }
}

impl From<i64> for Conditional {
    fn from(value: i64) -> Self {
        Conditional::Between(value - 1, value + 1)
    }
}

impl From<Conditional> for Range<i64> {
    fn from(value: Conditional) -> Self {
        match value {
            Conditional::Unconditional => panic!("Tried to resolve Unconditional"),
            Conditional::LessThan(x) => panic!("Tried to resolve Less Than"),
            Conditional::GreaterThan(x) => panic!("Tried to resolve Greater Than"),
            Conditional::Between(low, high) => {
                if (low + 1) >= high {
                    panic!("Tried to resolve between range but range invalid");
                }
                (low + 1)..high
            }
            Conditional::NotBetween(low, high) => panic!("Tried to resolve No Between"),
        }
    }
}

impl AddAssign<i64> for Conditional {
    fn add_assign(&mut self, rhs: i64) {
        *self = *self + rhs;
    }
}

impl Mul<i64> for Conditional {
    type Output = Conditional;
    fn mul(self, rhs: i64) -> Self::Output {
        match self {
            Self::Unconditional => Self::Unconditional,
            Self::LessThan(x) => {
                if rhs < 0 {
                    Self::GreaterThan(x * rhs)
                } else {
                    Self::LessThan(x * rhs)
                }
            }
            Self::GreaterThan(x) => {
                if rhs < 0 {
                    Self::LessThan(x * rhs)
                } else {
                    Self::GreaterThan(x * rhs)
                }
            }
            Self::Between(low, high) => {
                if rhs < 0 {
                    Self::Between(high * rhs, low * rhs)
                } else {
                    Self::Between(low * rhs, high * rhs)
                }
            }
            Self::NotBetween(low, high) => {
                if rhs < 0 {
                    Self::NotBetween(high * rhs, low * rhs)
                } else {
                    Self::NotBetween(low * rhs, high * rhs)
                }
            }
        }
    }
}

impl MulAssign<i64> for Conditional {
    fn mul_assign(&mut self, rhs: i64) {
        *self = *self * rhs;
    }
}

impl Add<Conditional> for Conditional {
    type Output = Vec<Conditional>;
    fn add(self, rhs: Conditional) -> Self::Output {
        use Conditional::*;
        match (self, rhs) {
            (Unconditional, o) | (o, Unconditional) => vec![o],
            (LessThan(a), LessThan(b)) => vec![LessThan(a.min(b))],
            (LessThan(lt), GreaterThan(gt)) | (GreaterThan(gt), LessThan(lt)) => {
                if (gt + 1) <= (lt - 1) {
                    vec![Between(gt, lt)]
                } else {
                    vec![]
                }
            }
            (LessThan(lt), Between(low, high)) | (Between(low, high), LessThan(lt)) => {
                if lt >= high {
                    // less than 9 (or 10), between 5 and 9
                    vec![Between(low, high)]
                } else if lt >= (low + 2) {
                    // less than 7 (or 8), between 5 and 9, only 6 (and 7) valid
                    vec![Between(low, lt)]
                } else {
                    // less than 6, between 5 and 9, no solutions
                    vec![]
                }
            }
            (LessThan(lt), NotBetween(low, high)) | (NotBetween(low, high), LessThan(lt)) => {
                if lt >= (high + 1) {
                    // less than 10 (or 11), not between 5 and 9, <6 and 9 (and 10)
                    vec![LessThan(low + 1), Between(high - 1, lt)]
                } else if lt >= (low + 1) {
                    // less than 6 (or 7), not between 5 and 9, <6
                    vec![LessThan(low + 1)]
                } else {
                    // less than 5 (or 4), not between 5 and 9, <5 (or 4)
                    vec![LessThan(lt)]
                }
            }
            (GreaterThan(a), GreaterThan(b)) => vec![GreaterThan(a.max(b))],
            (GreaterThan(gt), Between(low, high)) | (Between(low, high), GreaterThan(gt)) => {
                if gt <= low {
                    // greater than 5 (or 4), between 5 and 9, btw 5 and 9
                    vec![Between(low, high)]
                } else if gt <= (high - 2) {
                    // greater than 7 (or 6), between 5 and 9, btw 7 and 9 (or 6 and 9)
                    vec![Between(gt, high)]
                } else {
                    // greater than 8 (or 9), between 5 and 9, no solution
                    vec![]
                }
            }
            (GreaterThan(gt), NotBetween(low, high)) | (NotBetween(low, high), GreaterThan(gt)) => {
                if gt <= (low - 1) {
                    // Greater than 4 (or 3), nbtw 5 and 9, btw 4-6 (3-6), greater than 8
                    vec![Between(gt, low + 1), GreaterThan(high - 1)]
                } else if gt <= (high - 1) {
                    // Greater than 8 (or 7), nbtw 5 and 9, >8
                    vec![GreaterThan(high - 1)]
                } else {
                    // Greater than 9 (or 10), nbtw 5 and 9, >9 (>10)
                    vec![GreaterThan(gt)]
                }
            }
            (Between(a_low, a_high), Between(b_low, b_high)) => {
                let low = a_low.max(b_low);
                let high = a_high.min(b_high);
                if low <= high - 2 {
                    vec![Between(low, high)]
                } else {
                    vec![]
                }
            }

            (Between(b_low, b_high), NotBetween(nb_low, nb_high))
            | (NotBetween(nb_low, nb_high), Between(b_low, b_high)) => {
                // low window, high window       -
                // low_window with some overlap  -
                // fully encompassed low window  -
                // high window with some overlap
                // fully encompassed high window
                // no overlap
                let mut windows = vec![];
                if b_low <= (nb_low - 1) {
                    // Low overlap
                    //    if between(5,a) and nb(5,b)
                    if b_high <= (nb_low + 1) {
                        // fully encompassed in low section of nb
                        windows.push(Between(b_low, b_high));
                    } else if b_high <= nb_high {
                        // Partially encompassed in low section of nb
                        windows.push(Between(b_low, nb_low + 1));
                    } else {
                        // In both sections of nb
                        windows.push(Between(b_low, nb_low + 1));
                        windows.push(Between(nb_high - 1, b_high));
                    }
                } else if b_high >= (nb_high + 1) {
                    // No low overlap, but high overlap
                    if b_low >= nb_high - 1 {
                        // Fully encompassed in high section
                        windows.push(Between(b_low, b_high));
                    } else {
                        // Partially encompassed in high section
                        windows.push(Between(nb_high - 1, b_high));
                    }
                }
                windows
            }
            (NotBetween(a_low, a_high), NotBetween(b_low, b_high)) => {
                if a_low < b_low && a_high <= b_low {
                    // a is entirely below b
                    return vec![
                        LessThan(a_low + 1),
                        Between(a_high - 1, b_low + 1),
                        GreaterThan(b_high - 1),
                    ];
                }
                if b_low < a_low && b_high <= a_low {
                    // b is entirely below a
                    return vec![
                        LessThan(b_low + 1),
                        Between(b_high - 1, a_low + 1),
                        GreaterThan(a_high - 1),
                    ];
                }
                let low = a_low.min(b_low);
                let high = a_high.max(b_high);
                vec![NotBetween(low, high)]
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn conditional_combinations() {
        use Conditional::NotBetween as NB;
        use Conditional::*;
        // Unconditional
        assert_eq!(Unconditional + Unconditional, [Unconditional]);
        assert_eq!(Unconditional + LessThan(4), [LessThan(4)]);
        assert_eq!(Unconditional + Between(4, 6), [Between(4, 6)]);
        assert_eq!(Between(4, 6) + Unconditional, [Between(4, 6)]);

        // LT
        assert_eq!(LessThan(4) + LessThan(6), [LessThan(4)]);

        // GT
        assert_eq!(GreaterThan(4) + GreaterThan(6), [GreaterThan(6)]);

        // LT/GT
        //     Some Overlap
        assert_eq!(LessThan(10) + GreaterThan(1), [Between(1, 10)]);
        //     Right on
        assert_eq!(LessThan(5) + GreaterThan(5), []);
        assert_eq!(LessThan(6) + GreaterThan(5), []);
        assert_eq!(LessThan(7) + GreaterThan(5), [Between(5, 7)]);
        //     No overlap
        assert_eq!(LessThan(5) + GreaterThan(10), []);

        // LT/Between
        assert_eq!(LessThan(8) + Between(3, 7), [Between(3, 7)]);
        assert_eq!(LessThan(7) + Between(3, 7), [Between(3, 7)]);
        assert_eq!(LessThan(6) + Between(3, 7), [Between(3, 6)]);
        assert_eq!(LessThan(5) + Between(3, 7), [Between(3, 5)]);
        assert_eq!(LessThan(4) + Between(3, 7), []);

        // LT/Not Between
        assert_eq!(LessThan(8) + NotBetween(3, 7), [LessThan(4), Between(6, 8)]);
        assert_eq!(LessThan(7) + NotBetween(3, 7), [LessThan(4)]);
        assert_eq!(LessThan(6) + NotBetween(3, 7), [LessThan(4)]);
        assert_eq!(LessThan(5) + NotBetween(3, 7), [LessThan(4)]);
        assert_eq!(LessThan(4) + NotBetween(3, 7), [LessThan(4)]);
        assert_eq!(LessThan(3) + NotBetween(3, 7), [LessThan(3)]);

        // GT/Between
        assert_eq!(GreaterThan(8) + Between(3, 7), []);
        assert_eq!(GreaterThan(7) + Between(3, 7), []);
        assert_eq!(GreaterThan(6) + Between(3, 7), []);
        assert_eq!(GreaterThan(5) + Between(3, 7), [Between(5, 7)]);
        assert_eq!(GreaterThan(4) + Between(3, 7), [Between(4, 7)]);
        assert_eq!(GreaterThan(3) + Between(3, 7), [Between(3, 7)]);
        assert_eq!(GreaterThan(2) + Between(3, 7), [Between(3, 7)]);

        // GT/Not Between
        assert_eq!(GreaterThan(8) + NotBetween(3, 7), [GreaterThan(8)]);
        assert_eq!(GreaterThan(7) + NotBetween(3, 7), [GreaterThan(7)]);
        assert_eq!(GreaterThan(6) + NotBetween(3, 7), [GreaterThan(6)]);
        assert_eq!(GreaterThan(5) + NotBetween(3, 7), [GreaterThan(6)]);
        assert_eq!(GreaterThan(4) + NotBetween(3, 7), [GreaterThan(6)]);
        assert_eq!(GreaterThan(3) + NotBetween(3, 7), [GreaterThan(6)]);
        assert_eq!(
            GreaterThan(2) + NotBetween(3, 7),
            [Between(2, 4), GreaterThan(6)]
        );

        // Between - Between
        //     Fully overlapping
        assert_eq!(Between(4, 6) + Between(3, 7), [Between(4, 6)]);
        //     Low overlap
        assert_eq!(Between(2, 6) + Between(3, 7), [Between(3, 6)]);
        //     High overlap
        assert_eq!(Between(4, 10) + Between(3, 7), [Between(4, 7)]);
        //     No overlap
        assert_eq!(Between(1, 10) + Between(20, 30), []);
        // Right on
        assert_eq!(Between(4, 6) + Between(4, 10), [Between(4, 6)]);
        assert_eq!(Between(4, 6) + Between(5, 10), []);
        assert_eq!(Between(4, 6) + Between(6, 10), []);
        assert_eq!(Between(1, 4) + Between(4, 10), []);

        // Between/Not Between
        assert_eq!(Between(0, 2) + NB(3, 9), [Between(0, 2)]);
        assert_eq!(Between(1, 3) + NB(3, 9), [Between(1, 3)]);
        assert_eq!(Between(1, 4) + NB(3, 9), [Between(1, 4)]);
        assert_eq!(Between(1, 7) + NB(3, 9), [Between(1, 4)]);
        assert_eq!(Between(2, 7) + NB(3, 9), [Between(2, 4)]);
        assert_eq!(Between(3, 7) + NB(3, 9), []);
        assert_eq!(Between(1, 9) + NB(3, 9), [Between(1, 4)]);
        assert_eq!(Between(2, 9) + NB(3, 9), [Between(2, 4)]);
        assert_eq!(Between(3, 9) + NB(3, 9), []);
        assert_eq!(Between(1, 10) + NB(3, 9), [Between(1, 4), Between(8, 10)]);
        assert_eq!(Between(2, 10) + NB(3, 9), [Between(2, 4), Between(8, 10)]);
        assert_eq!(Between(3, 10) + NB(3, 9), [Between(8, 10)]);
        assert_eq!(Between(7, 12) + NB(3, 9), [Between(8, 12)]);
        assert_eq!(Between(8, 12) + NB(3, 9), [Between(8, 12)]);
        assert_eq!(Between(9, 12) + NB(3, 9), [Between(9, 12)]);

        // Between/Not Between
        assert_eq!(
            NB(0, 2) + NB(3, 9),
            [LessThan(1), Between(1, 4), GreaterThan(8)]
        );

        assert_eq!(
            NB(0, 3) + NB(3, 9),
            [LessThan(1), Between(2, 4), GreaterThan(8)]
        );
        assert_eq!(NB(0, 4) + NB(3, 9), [NB(0, 9)]);
        assert_eq!(NB(0, 5) + NB(3, 9), [NB(0, 9)]);
        assert_eq!(NB(0, 6) + NB(3, 9), [NB(0, 9)]);
        assert_eq!(NB(0, 7) + NB(3, 9), [NB(0, 9)]);
        assert_eq!(NB(0, 8) + NB(3, 9), [NB(0, 9)]);
        assert_eq!(NB(0, 9) + NB(3, 9), [NB(0, 9)]);
        assert_eq!(NB(0, 10) + NB(3, 9), [NB(0, 10)]);
        assert_eq!(NB(0, 11) + NB(3, 9), [NB(0, 11)]);
        assert_eq!(NB(1, 11) + NB(3, 9), [NB(1, 11)]);
        assert_eq!(NB(2, 11) + NB(3, 9), [NB(2, 11)]);
        assert_eq!(NB(3, 11) + NB(3, 9), [NB(3, 11)]);
        assert_eq!(NB(4, 11) + NB(3, 9), [NB(3, 11)]);
        assert_eq!(NB(5, 11) + NB(3, 9), [NB(3, 11)]);
        assert_eq!(NB(6, 11) + NB(3, 9), [NB(3, 11)]);
        assert_eq!(NB(7, 11) + NB(3, 9), [NB(3, 11)]);
        assert_eq!(NB(8, 11) + NB(3, 9), [NB(3, 11)]);
        assert_eq!(
            NB(9, 11) + NB(3, 9),
            [LessThan(4), Between(8, 10), GreaterThan(10)]
        );

        // Spot
        assert_eq!(Between(2384, 2386) + LessThan(2385), []);
    }

    #[test]
    fn simplify() {
        let conds: Vec<Conditional> = vec![2000.into(), 2001.into()];
        let simplified = simplify_conditional_vec(conds);
        assert_eq!(simplified, vec![Conditional::Between(1999, 2002)]);
    }
}
