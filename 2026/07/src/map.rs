use std::cell::UnsafeCell;
use std::rc::Rc;

use rustc_hash::{FxHashMap, FxHashSet};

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

    pub fn resolve_and_get(&self, id: &str) -> Coord {
        dbg!("Resolve and get");
        dbg!(id);
        let current = self.get(id);
        match current {
            RelationType::Absolute(c) => c.to_owned(),
            RelationType::Between(a, b) => {
                let a = self.resolve_and_get(a);
                let b = self.resolve_and_get(b);
                let calc_coord = calculate_between(a, b);
                *current = RelationType::Absolute(calc_coord);
                calc_coord
            }
            RelationType::DistanceFrom(a, d) => {
                let a = self.resolve_and_get(a);
                let calc_coord = Coord {
                    x: a.x + d.x_dist,
                    y: a.y + d.y_dist,
                };
                *current = RelationType::Absolute(calc_coord);
                calc_coord
            }
            RelationType::DoubleDist(_, _) => panic!("TODO"),
        }
    }

    #[allow(clippy::mut_from_ref)]
    fn get(&self, id: &str) -> &mut RelationType {
        dbg!(id);
        let element = self.0.get(id).unwrap();
        unsafe { &mut *element.get() }
    }

    pub fn find_x(&self) {
        let mut hashset = FxHashSet::<Coord>::default();
        for id in self.0.keys() {
            hashset.insert(self.resolve_and_get(id));
        }
        // for value in self.0.values() {
        //     let value = unsafe { (*value.get()).clone() };
        //     if let RelationType::Absolute(value) = value {
        //         hashset.insert(value);
        //         // dbg!(value);
        //         // panic!("Ahh");
        //     };
        // }
        for coord in &hashset {
            if hashset.contains(&Coord {
                x: coord.x + 1,
                y: coord.y - 1,
            }) && hashset.contains(&Coord {
                x: coord.x + 1,
                y: coord.y + 1,
            }) && hashset.contains(&Coord {
                x: coord.x - 1,
                y: coord.y - 1,
            }) && hashset.contains(&Coord {
                x: coord.x - 1,
                y: coord.y + 1,
            }) {
                panic!("DONE");
            }
        }
    }
}

fn calculate_between(a: Coord, b: Coord) -> Coord {
    Coord {
        x: (a.x + b.x) / 2,
        y: (a.y + b.y) / 2,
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
        let coord = map.resolve_and_get("A");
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
        let coord = map.resolve_and_get("C");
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
        let coord = map.resolve_and_get("B");
        assert_eq!(coord.x, -30);
        assert_eq!(coord.y, 103);
    }
}
