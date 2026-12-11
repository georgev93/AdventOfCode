use std::cell::UnsafeCell;
use std::rc::Rc;

use rustc_hash::{FxHashMap, FxHashSet};

use crate::{
    coord::Coord,
    linear::equation::Equation,
    locations::{Distance, Relation, RelationID, RelationType},
};

#[derive(Default, Debug)]
pub struct Map(FxHashMap<RelationID, Box<UnsafeCell<RelationType>>>);

pub enum Usefulness {
    NotUsefulYet,
    Useful,
    FullyUsed,
}

impl Map {
    pub fn push(&mut self, relation: Relation) {
        self.0
            .insert(relation.id, Box::new(UnsafeCell::new(relation.rel_type)));
    }

    pub fn push_if_helpful(&mut self, relation: Relation) -> Usefulness {
        if !self.0.contains_key(&relation.id) {
            if relation
                .used_ids()
                .iter()
                .skip(1)
                .all(|id| !self.0.contains_key(id))
            {
                return Usefulness::NotUsefulYet;
            }
            self.push(relation);
            return Usefulness::Useful;
        }
        if relation
            .used_ids()
            .iter()
            .all(|id| matches!(self.get(id), Some(RelationType::Absolute(_))))
        {
            return Usefulness::FullyUsed;
        }
        let alternatives = relation.get_alternates();
        for alt_relation in alternatives.into_iter() {
            if !self.0.contains_key(&alt_relation.id) {
                self.push(alt_relation);
            }
        }
        Usefulness::Useful
    }

    pub fn push_stronger_alternate(&mut self, relation: Relation) -> bool {
        let Some(existing_rel_type) = self.get(&relation.id) else {
            panic!("how are we here");
        };
        if matches!(existing_rel_type, RelationType::Absolute(_)) {
            return false;
        }
        self.push(relation);
        true
    }

    pub fn get_equations(&self) -> Vec<Equation> {
        let mut out = vec![];
        for (id, rel_type) in &self.0 {
            out.push(
                Relation {
                    id: id.clone(),
                    rel_type: unsafe { rel_type.get().as_ref().unwrap() }.clone(),
                }
                .into(),
            );
        }
        out
        // id.get().as_ref().unwrap()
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

    pub fn resolve_and_get_or_rules(
        &self,
        id: impl AsRef<str>,
        visited: Vec<String>,
    ) -> Option<Vec<Relation>> {
        let id = id.as_ref();
        dbg!(&id);
        let current = self.get_mut(id)?;
        if visited.contains(&id.to_owned()) {
            return Some(vec![]);
        }
        let mut visited = visited;
        visited.push(id.to_owned());
        match current {
            RelationType::Absolute(c) => Some(vec![Relation {
                id: id.to_owned(),
                rel_type: RelationType::Absolute(c.to_owned()),
            }]),
            RelationType::Between(a_id, b_id) => {
                let a = self.resolve_and_get_or_rules(a_id, visited.clone())?;
                let b = self.resolve_and_get_or_rules(b_id, visited.clone())?;
                match (just_value_if_abs(&a), just_value_if_abs(&b)) {
                    (Some(a_coord), Some(b_coord)) => {
                        let calc_coord = calculate_between(a_coord, b_coord);
                        *current = RelationType::Absolute(calc_coord);
                        Some(vec![Relation {
                            id: id.to_owned(),
                            rel_type: RelationType::Absolute(calc_coord),
                        }])
                    }
                    (_, _) => {
                        let current_relation = Relation {
                            id: id.to_owned(),
                            rel_type: current.clone(),
                        };
                        Some(a.into_iter().chain(b).chain([current_relation]).collect())
                    }
                }
            }
            RelationType::DistanceFrom(a, d) => {
                let a = self.resolve_and_get_or_rules(a, visited)?;
                if let Some(a_coord) = just_value_if_abs(&a) {
                    let calc_coord = a_coord + d.to_owned();
                    *current = RelationType::Absolute(calc_coord);
                    Some(vec![Relation {
                        id: id.to_owned(),
                        rel_type: current.clone(),
                    }])
                } else {
                    let current_relation = Relation {
                        id: id.to_owned(),
                        rel_type: current.clone(),
                    };
                    Some(a.into_iter().chain([current_relation]).collect())
                }
            }
            RelationType::DoubleDist(a_id, b_id) => {
                let a = self.resolve_and_get_or_rules(&a_id, visited.clone())?;
                let b = self.resolve_and_get_or_rules(&b_id, visited.clone())?;
                match (just_value_if_abs(&a), just_value_if_abs(&b)) {
                    (Some(a_coord), Some(b_coord)) => {
                        let calc_coord = calculate_double(a_coord, b_coord);
                        *current = RelationType::Absolute(calc_coord);
                        Some(vec![Relation {
                            id: id.to_owned(),
                            rel_type: RelationType::Absolute(calc_coord),
                        }])
                    }
                    _ => {
                        let current_rel_type =
                            RelationType::Between(a_id.to_owned(), id.to_owned());
                        let current_relation = Relation {
                            id: b_id.to_owned(),
                            rel_type: current_rel_type,
                        };
                        Some(a.into_iter().chain(b).chain([current_relation]).collect())
                    }
                }
            }
        }
    }

    #[allow(clippy::mut_from_ref)]
    fn get_mut(&self, id: &str) -> Option<&mut RelationType> {
        self.0.get(id).map(|e| unsafe { &mut *e.get() })
    }

    fn get(&self, id: &str) -> Option<&RelationType> {
        self.0
            .get(id)
            .map(|id| unsafe { id.get().as_ref().unwrap() })
    }

    pub fn resolve_all(&mut self) -> u64 {
        let mut hashset = FxHashSet::<Coord>::default();
        for id in self.0.keys() {
            if let Some(id) = self.resolve_and_get(id, vec![]) {
                hashset.insert(id);
            }
        }
        hashset.len() as u64
    }

    pub fn remove_junk(&mut self) {
        let key_list: Vec<String> = self.0.keys().cloned().collect();
        // let mut referenced_ids = self
        //     .0
        //     .values()
        //     .flat_map(|r| unsafe { r.get().as_ref() }.unwrap().needed_ids())
        //     .collect::<Vec<String>>();
        let mut safe_hashmap = FxHashMap::default();
        for thing in &self.0 {
            safe_hashmap.insert(
                thing.0.clone(),
                (unsafe { thing.1.get().as_ref() }).unwrap().clone(),
            );
        }
        for key in &key_list {
            if matches!(self.get(key).unwrap(), RelationType::Absolute(_)) {
                continue;
            }
            let mut hashmap_clone = safe_hashmap.clone();
            let current_rel_type = hashmap_clone.remove(key).unwrap();
            let involved_ids_in_hashmap: Vec<String> = hashmap_clone
                .into_iter()
                .flat_map(|(id, rel_type)| {
                    let mut ret_val = vec![id];
                    ret_val.extend(rel_type.needed_ids());
                    ret_val
                })
                .collect::<Vec<String>>();
            let mut involved_id_hashset = FxHashSet::default();
            for invovled_id in involved_ids_in_hashmap {
                involved_id_hashset.insert(invovled_id);
            }
            let mut curr_involved_ids: Vec<String> = vec![key.clone()];
            curr_involved_ids.extend(current_rel_type.needed_ids());
            if curr_involved_ids
                .iter()
                .all(|id| !involved_id_hashset.contains(id))
            {
                dbg!(curr_involved_ids);
                dbg!("REMOVING");
                dbg!(&key);
                self.0.remove(key);
            }
        }
    }

    pub fn invert_bad_relations(&mut self) -> bool {
        let mut hashset = FxHashSet::<String>::default();
        for relation_id in self.0.keys() {
            let relation = self.get(relation_id).unwrap();
            let referenced_ids = relation.needed_ids();
            if !referenced_ids
                .into_iter()
                .all(|id| self.0.contains_key(&id))
            {
                dbg!(relation_id);
                hashset.insert(relation_id.clone());
            }
        }

        if hashset.is_empty() {
            return false;
        }

        let mut new_relations = Vec::new();
        for bad_id in hashset.iter() {
            let bad_relation_type = self.get(bad_id).unwrap().clone();
            self.0.remove(bad_id);
            let reconstructed_relation = Relation {
                id: bad_id.clone(),
                rel_type: bad_relation_type,
            };
            new_relations.extend(reconstructed_relation.get_alternates());
        }
        new_relations.sort();
        new_relations.dedup();
        for new_relation in new_relations {
            self.push(new_relation);
        }

        true
    }

    pub fn find_x(&mut self) -> bool {
        // self.remove_junk();
        // for _ in 0..10 {
        //     if !self.invert_bad_relations() {
        //         dbg!(" YOU DID IT!!!");
        //     }
        // }
        let mut hashset = FxHashSet::<Coord>::default();
        for id in self.0.keys() {
            if let Some(id) = self.resolve_and_get(id, vec![]) {
                hashset.insert(id);
            }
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
            dbg!(coord);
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
                return true;
            }
        }
        false
    }

    pub fn find_actual_x(&mut self) -> bool {
        let coord = self.get("X").unwrap();
        dbg!(coord);
        true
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

fn just_value_if_abs(input: &Vec<Relation>) -> Option<Coord> {
    if input.len() != 1 {
        return None;
    }
    match input[0].rel_type {
        RelationType::Absolute(c) => Some(c),
        _ => None,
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
