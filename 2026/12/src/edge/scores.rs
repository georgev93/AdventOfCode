use crate::direction::Direction;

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
}
