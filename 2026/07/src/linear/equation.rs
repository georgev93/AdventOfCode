use std::hash::Hash;

use crate::coord::Coord;
use crate::locations::{Relation, RelationID, RelationType};

#[derive(Debug, Clone)]
pub struct Term {
    pub variable: RelationID,
    pub coefficient: f64,
}

impl Hash for Term {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.variable.hash(state);
    }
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

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Equation {
    pub terms: Vec<Term>,
    pub rhs: Coord,
}

impl Hash for Equation {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.terms.hash(state);
    }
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

impl Equation {
    pub fn get_related_variables(&self) -> Vec<RelationID> {
        let mut relation_ids: Vec<RelationID> = Vec::new();
        for term in &self.terms {
            relation_ids.push(term.variable.clone());
        }
        relation_ids
    }

    pub fn uses_variable(&self, id: impl AsRef<str>) -> bool {
        let id = id.as_ref().to_owned();
        self.get_related_variables().contains(&id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn abs_instantiation() {
        let abs_rule: Equation = Relation::from("A is at 3,4").into();
        assert_eq!(
            abs_rule,
            Equation {
                terms: vec![Term {
                    variable: "A".into(),
                    coefficient: 1.0
                }],
                rhs: Coord { x: 3, y: 4 }
            }
        );
    }

    #[test]
    fn between_instantiation() {
        let between_rule: Equation = Relation::from("D is between E and B").into();
        assert_eq!(
            between_rule,
            Equation {
                terms: vec![
                    Term {
                        variable: "B".into(),
                        coefficient: 0.5
                    },
                    Term {
                        variable: "D".into(),
                        coefficient: -1.0
                    },
                    Term {
                        variable: "E".into(),
                        coefficient: 0.5
                    }
                ],
                rhs: Coord { x: 0, y: 0 }
            }
        );
    }

    #[test]
    fn double_instantiation() {
        let double_rule: Equation = Relation {
            id: "B".into(),
            rel_type: RelationType::DoubleDist("E".into(), "D".into()),
        }
        .into();
        assert_eq!(
            double_rule,
            Equation {
                terms: vec![
                    Term {
                        variable: "B".into(),
                        coefficient: 0.5
                    },
                    Term {
                        variable: "D".into(),
                        coefficient: -1.0
                    },
                    Term {
                        variable: "E".into(),
                        coefficient: 0.5
                    }
                ],
                rhs: Coord { x: 0, y: 0 }
            }
        );
        assert_eq!(double_rule, Relation::from("B is between E and D").into())
    }

    #[test]
    fn dist_instantiation() {
        let between_rule: Equation = Relation::from("B is +17,-161 from A").into();
        assert_eq!(
            between_rule,
            Equation {
                terms: vec![
                    Term {
                        variable: "A".into(),
                        coefficient: 0.5
                    },
                    Term {
                        variable: "B".into(),
                        coefficient: 0.5
                    }
                ],
                rhs: Coord { x: 17, y: -161 }
            }
        );
    }
}
