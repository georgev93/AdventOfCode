use super::Edge;
use crate::{direction::Direction, edge::InteriorEdge};

#[derive(Debug, Clone)]
pub struct EdgeScores<E: Edge>(Vec<(E, usize)>);

impl<E: Edge> EdgeScores<E> {
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub fn new_empty() -> Self {
        Self(Vec::with_capacity(4))
    }

    pub fn try_add_score(&mut self, edge: impl Into<E>, score: usize) -> bool {
        let edge: E = edge.into();
        if self.0.iter().map(|(e, _)| e).any(|e| *e == edge.to_owned()) {
            false
        } else {
            self.0.push((edge.into(), score));
            true
        }
    }

    pub fn from_opt_arr(input: &[Option<usize>; 4]) -> Self {
        let mut new_vec: Vec<(E, usize)> = Vec::with_capacity(4);
        for (dir_idx, score_opt) in input.iter().enumerate() {
            let Some(score) = score_opt else {
                continue;
            };
            let dir = Direction::from(dir_idx);
            new_vec.push((dir.into(), *score));
        }
        Self(new_vec)
    }

    pub fn as_interior_edges_vec(&self) -> Vec<(InteriorEdge, usize)> {
        self.0.iter().cloned().map(|(e, s)| (e.into(), s)).collect()
    }

    pub fn as_interior_arr(&self) -> [Option<usize>; 4] {
        [
            self.0
                .iter()
                .filter_map(|(e, s)| {
                    if *e == E::from(Direction::North) {
                        Some(*s)
                    } else {
                        None
                    }
                })
                .last(),
            self.0
                .iter()
                .filter_map(|(e, s)| {
                    if *e == E::from(Direction::East) {
                        Some(*s)
                    } else {
                        None
                    }
                })
                .last(),
            self.0
                .iter()
                .filter_map(|(e, s)| {
                    if *e == E::from(Direction::South) {
                        Some(*s)
                    } else {
                        None
                    }
                })
                .last(),
            self.0
                .iter()
                .filter_map(|(e, s)| {
                    if *e == E::from(Direction::West) {
                        Some(*s)
                    } else {
                        None
                    }
                })
                .last(),
        ]
    }
}
