use std::cell::UnsafeCell;

use rustc_hash::FxHashMap;

use crate::{
    coord::Coord,
    locations::{Relation, RelationID, RelationType},
};

#[derive(Default, Debug)]
pub struct Map(FxHashMap<RelationID, Box<UnsafeCell<RelationType>>>);

impl Map {
    pub fn push(&mut self, relation: Relation) {
        self.0
            .insert(relation.id, Box::new(UnsafeCell::new(relation.rel_type)));
    }

    pub fn resolve_and_get(&self, id: impl AsRef<str>, visited: Vec<String>) -> Option<Coord> {
        let id = id.as_ref();
        let current = self.get_mut(id)?;
        if visited.contains(&id.to_owned()) {
            return None;
        }
        let mut visited = visited;
        visited.push(id.to_owned());
        match current {
            RelationType::Absolute(c) => Some(c.to_owned()),
            RelationType::Between(a, b) => {
                let a = self.resolve_and_get(a, visited.clone())?;
                let b = self.resolve_and_get(b, visited)?;
                let calc_coord = calculate_between(a, b);
                *current = RelationType::Absolute(calc_coord);
                Some(calc_coord)
            }
            RelationType::DistanceFrom(a, d) => {
                let a = self.resolve_and_get(a, visited)?;
                let calc_coord = Coord {
                    x: a.x + d.x_dist,
                    y: a.y + d.y_dist,
                };
                *current = RelationType::Absolute(calc_coord);
                Some(calc_coord)
            }
            RelationType::DoubleDist(a, b) => {
                let a = self.resolve_and_get(a, visited.clone())?;
                let b = self.resolve_and_get(b, visited)?;
                let calc_coord = calculate_double(a, b);
                *current = RelationType::Absolute(calc_coord);
                Some(calc_coord)
            }
        }
    }

    #[allow(clippy::mut_from_ref)]
    fn get_mut(&self, id: &str) -> Option<&mut RelationType> {
        self.0.get(id).map(|e| unsafe { &mut *e.get() })
    }
}

fn calculate_between(a: Coord, b: Coord) -> Coord {
    Coord {
        x: (a.x + b.x) / 2,
        y: (a.y + b.y) / 2,
    }
}

fn calculate_double(a: Coord, b: Coord) -> Coord {
    Coord {
        x: 2 * b.x - a.x,
        y: 2 * b.y - a.y,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn get_absolute() {
        let mut map = Map::default();
        map.push(Relation {
            id: "A".to_owned(),
            rel_type: RelationType::Absolute(Coord { x: 123, y: 456 }),
        });
        let coord = map.resolve_and_get("A", vec![]).unwrap();
        assert_eq!(coord.x, 123);
        assert_eq!(coord.y, 456);
    }

    #[test]
    fn get_between() {
        let mut map = Map::default();
        map.push(Relation {
            id: "A".to_owned(),
            rel_type: RelationType::Absolute(Coord { x: 0, y: 100 }),
        });
        map.push(Relation {
            id: "B".to_owned(),
            rel_type: RelationType::Absolute(Coord { x: 100, y: 100 }),
        });
        map.push(Relation {
            id: "C".to_owned(),
            rel_type: RelationType::Between("A".to_owned(), "B".to_owned()),
        });
        let coord = map.resolve_and_get("C", vec![]).unwrap();
        assert_eq!(coord.x, 50);
        assert_eq!(coord.y, 100);
    }

    #[test]
    fn get_dist() {
        let mut map = Map::default();
        map.push(Relation {
            id: "A".to_owned(),
            rel_type: RelationType::Absolute(Coord { x: -20, y: 100 }),
        });
        map.push(Relation {
            id: "B".to_owned(),
            rel_type: RelationType::DistanceFrom(
                "A".to_owned(),
                crate::locations::Distance {
                    x_dist: -10,
                    y_dist: 3,
                },
            ),
        });
        let coord = map.resolve_and_get("B", vec![]).unwrap();
        assert_eq!(coord.x, -30);
        assert_eq!(coord.y, 103);
    }

    #[test]
    fn get_double() {
        let mut map = Map::default();
        map.push(Relation {
            id: "A".to_owned(),
            rel_type: RelationType::Absolute(Coord { x: 0, y: 100 }),
        });
        map.push(Relation {
            id: "B".to_owned(),
            rel_type: RelationType::Absolute(Coord { x: 100, y: 100 }),
        });
        map.push(Relation {
            id: "C".to_owned(),
            rel_type: RelationType::DoubleDist("A".to_owned(), "B".to_owned()),
        });
        let coord = map.resolve_and_get("C", vec![]).unwrap();
        assert_eq!(coord.x, 200);
        assert_eq!(coord.y, 100);
    }
}
