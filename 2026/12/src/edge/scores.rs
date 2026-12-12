use crate::{direction::Direction, edge::IncomingEdge};

#[derive(Debug, Clone)]
pub struct EdgeScores {
    pub dir: Direction,
    pub scores: Vec<Option<usize>>,
}

impl EdgeScores {
    pub fn is_empty(&self) -> bool {
        self.scores.iter().all(|s| s.is_none())
    }
}

impl EdgeScores {
    pub fn new(dir: Direction, scores: Vec<Option<usize>>) -> Self {
        Self { dir, scores }
    }

    pub fn as_incoming_edges(&self) -> Vec<(IncomingEdge, usize)> {
        let mut ret_val = vec![];
        for (offset, &score) in self.scores.iter().enumerate() {
            if let Some(score) = score {
                ret_val.push((IncomingEdge::new(self.dir, offset), score));
            }
        }
        ret_val
    }
}
