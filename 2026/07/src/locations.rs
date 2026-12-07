use std::ops::{Add, Mul, Neg};

use crate::{
    coord::Coord,
    locations::RelationType::{Absolute, DistanceFrom},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Distance {
    pub x_dist: i64,
    pub y_dist: i64,
}

impl Neg for Distance {
    type Output = Self;
    fn neg(self) -> Self::Output {
        Self {
            x_dist: -self.x_dist,
            y_dist: -self.y_dist,
        }
    }
}

impl From<Coord> for Distance {
    fn from(value: Coord) -> Self {
        Distance {
            x_dist: value.x,
            y_dist: value.y,
        }
    }
}

impl<T: Into<Distance>> Add<T> for Coord {
    type Output = Coord;
    fn add(self, rhs: T) -> Self::Output {
        let dist = rhs.into();
        Coord {
            x: self.x + dist.x_dist,
            y: self.y + dist.y_dist,
        }
    }
}

impl Mul<i64> for Distance {
    type Output = Distance;
    fn mul(self, rhs: i64) -> Self::Output {
        Distance {
            x_dist: self.x_dist * rhs,
            y_dist: self.y_dist * rhs,
        }
    }
}

pub type RelationID = String;

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum RelationType {
    Absolute(Coord),
    DistanceFrom(RelationID, Distance),
    Between(RelationID, RelationID),
    DoubleDist(RelationID, RelationID),
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Relation {
    pub id: RelationID,
    pub rel_type: RelationType,
}

impl<T: AsRef<str>> From<T> for Relation {
    fn from(value: T) -> Self {
        let value_sp_sep = value.as_ref().split(' ').collect::<Vec<_>>();
        let id = value_sp_sep[0].to_owned();
        let rel_type = match value_sp_sep[2] {
            "at" => {
                let coord_str = value_sp_sep[3];
                let (x, y) = coord_str.split_once(',').unwrap();
                RelationType::Absolute(Coord::from((
                    x.parse::<i64>().unwrap(),
                    y.parse::<i64>().unwrap(),
                )))
            }
            "between" => {
                RelationType::Between(value_sp_sep[3].to_owned(), value_sp_sep[5].to_owned())
            }
            _ => {
                let dist_str = value_sp_sep[2];
                let (x_dist, y_dist) = dist_str.split_once(',').unwrap();
                let dist = Distance {
                    x_dist: x_dist.parse::<i64>().unwrap(),
                    y_dist: y_dist.parse::<i64>().unwrap(),
                };
                let other_id = value_sp_sep[4].to_owned();
                RelationType::DistanceFrom(other_id, dist)
            }
        };
        Self { id, rel_type }
    }
}

impl RelationType {
    pub fn needed_ids(&self) -> Vec<String> {
        match &self {
            RelationType::Between(a, b) => vec![a.clone(), b.clone()],
            RelationType::DoubleDist(a, b) => vec![a.clone(), b.clone()],
            RelationType::Absolute(_) => vec![],
            RelationType::DistanceFrom(a, _) => vec![a.clone()],
        }
    }
}

impl Relation {
    pub fn get_alternates(&self) -> Vec<Self> {
        match &self.rel_type {
            RelationType::Absolute(_) => vec![],
            RelationType::DistanceFrom(other, dist) => vec![Self {
                id: other.clone(),
                rel_type: DistanceFrom(self.id.clone(), -dist.to_owned()),
            }],
            RelationType::DoubleDist(a, b) => {
                vec![
                    Self {
                        id: b.clone(),
                        rel_type: RelationType::Between(a.clone(), self.id.clone()),
                    },
                    Self {
                        id: a.clone(),
                        rel_type: RelationType::DoubleDist(self.id.clone(), b.clone()),
                    },
                ]
            }
            RelationType::Between(a, b) => vec![
                Self {
                    id: a.clone(),
                    rel_type: RelationType::DoubleDist(b.clone(), self.id.clone()),
                },
                Self {
                    id: b.clone(),
                    rel_type: RelationType::DoubleDist(a.clone(), self.id.clone()),
                },
            ],
        }
    }

    pub fn used_ids(&self) -> Vec<String> {
        let mut ret_val = vec![self.id.clone()];
        ret_val.extend(self.rel_type.needed_ids());
        ret_val
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn instantiation_line1() {
        let line: Relation = "A is at 123,456".into();
        let expected_coord = Coord { x: 123, y: 456 };
        assert_eq!(line.id, "A");
        assert_eq!(line.rel_type, RelationType::Absolute(expected_coord));
        assert!(line.get_alternates().is_empty());
    }

    #[test]
    fn instantiation_line2() {
        let line: Relation = "B is +17,-161 from A".into();
        let expected_dist_to = String::from("A");
        let expected_dist = Distance {
            x_dist: 17,
            y_dist: -161,
        };
        assert_eq!(line.id, "B");
        assert_eq!(
            line.rel_type,
            RelationType::DistanceFrom(expected_dist_to, expected_dist)
        );

        let expected_inverted_distance = Distance {
            x_dist: -17,
            y_dist: 161,
        };
        let alternates = line.get_alternates();
        assert_eq!(alternates.len(), 1);
        assert_eq!(alternates[0].id, "A");
        assert_eq!(
            alternates[0].rel_type,
            RelationType::DistanceFrom("B".to_owned(), expected_inverted_distance)
        );
    }

    #[test]
    fn instantiation_line3() {
        let line: Relation = "C is -91,+60 from D".into();
        let expected_dist_to = String::from("D");
        let expected_dist = Distance {
            x_dist: -91,
            y_dist: 60,
        };
        assert_eq!(line.id, "C");
        assert_eq!(
            line.rel_type,
            RelationType::DistanceFrom(expected_dist_to, expected_dist)
        );
    }

    #[test]
    fn instantiation_line4() {
        let line: Relation = "E is at 10379,13888".into();
        let expected_coord = Coord { x: 10379, y: 13888 };
        assert_eq!(line.id, "E");
        assert_eq!(line.rel_type, RelationType::Absolute(expected_coord));
    }

    #[test]
    fn instantiation_line5() {
        let line: Relation = "G is +0,-0 from H".into();
        let expected_dist_to = String::from("H");
        let expected_dist = Distance {
            x_dist: 0,
            y_dist: 0,
        };
        assert_eq!(line.id, "G");
        assert_eq!(
            line.rel_type,
            RelationType::DistanceFrom(expected_dist_to, expected_dist)
        );
    }

    #[test]
    fn instantiation_line6() {
        let line: Relation = "SHOVEL is between F and C".into();
        assert_eq!(line.id, "SHOVEL");
        assert_eq!(
            line.rel_type,
            RelationType::Between("F".to_owned(), "C".to_owned())
        );

        let alternates = line.get_alternates();
        assert_eq!(alternates.len(), 2);
        assert_eq!(alternates[0].id, "F");
        assert_eq!(alternates[1].id, "C");
        assert_eq!(
            alternates[0].rel_type,
            RelationType::DoubleDist("C".to_owned(), "SHOVEL".to_owned())
        );
        assert_eq!(
            alternates[1].rel_type,
            RelationType::DoubleDist("F".to_owned(), "SHOVEL".to_owned())
        );
    }

    #[test]
    fn instantiation_line7() {
        let line: Relation = "F is at 9960,13817".into();
        let expected_coord = Coord { x: 9960, y: 13817 };
        assert_eq!(line.id, "F");
        assert_eq!(line.rel_type, RelationType::Absolute(expected_coord));
    }

    #[test]
    fn instantiation_line8() {
        let line: Relation = "D is between E and B".into();
        assert_eq!(line.id, "D");
        assert_eq!(
            line.rel_type,
            RelationType::Between("E".to_owned(), "B".to_owned())
        );
    }
}
