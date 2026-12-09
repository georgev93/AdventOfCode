use crate::coord::Coord;
use crate::locations::{Relation, RelationID, RelationType};

#[derive(Debug, Clone)]
pub struct Term {
    pub variable: RelationID,
    pub coefficient: f64,
}

impl PartialOrd for Term {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Term {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.variable.cmp(&other.variable)
    }
}

impl PartialEq for Term {
    fn eq(&self, other: &Self) -> bool {
        self.variable == other.variable
    }
}

impl Eq for Term {}

pub struct Equation {
    pub terms: Vec<Term>,
    pub rhs: Coord,
}

impl From<Relation> for Equation {
    fn from(value: Relation) -> Self {
        let mut terms: Vec<Term> = Vec::new();
        match value.rel_type {
            // z is Absolute(c) --> z = c
            RelationType::Absolute(c) => {
                terms.push(Term {
                    variable: value.id,
                    coefficient: 1.0,
                });
                Self { terms, rhs: c }
            }

            // z is Between(x, y) --> (x + y) / 2 = z
            //    0.5x + 0.5y - z = 0
            RelationType::Between(a, b) => {
                terms.push(Term {
                    variable: a,
                    coefficient: 0.5,
                });
                terms.push(Term {
                    variable: b,
                    coefficient: 0.5,
                });
                terms.push(Term {
                    variable: value.id,
                    coefficient: -1.0,
                });
                terms.sort();
                Self {
                    terms,
                    rhs: Coord::default(),
                }
            }

            // z is DistanceFrom(x, c) -->  x + c = z
            //     x - z = c
            RelationType::DistanceFrom(a, d) => {
                terms.push(Term {
                    variable: a,
                    coefficient: 1.0,
                });
                terms.push(Term {
                    variable: value.id,
                    coefficient: -1.0,
                });
                terms.sort();
                Self {
                    terms,
                    rhs: Coord::default() + d,
                }
            }

            // z is DoubleDist(x, y) --> (y - x) + y = z
            //     -x + 2y - z = 0
            //         0.5x + 0.5z - y = 0, so "z is DoubleDist(x, y)" is "y is Between(x, z)"
            RelationType::DoubleDist(a, b) => {
                terms.push(Term {
                    variable: a,
                    coefficient: 0.5,
                });
                terms.push(Term {
                    variable: b,
                    coefficient: 0.5,
                });
                terms.push(Term {
                    variable: value.id,
                    coefficient: -1.0,
                });
                terms.sort();
                Self {
                    terms,
                    rhs: Coord::default(),
                }
            }
        }
    }
}
