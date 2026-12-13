mod incoming;
mod outgoing;
mod scores;

use std::{fmt::Debug, ops::Neg};

pub use incoming::InteriorEdge;
pub use outgoing::ExteriorEdge;
pub use scores::EdgeScores;

use crate::{coord::Coord, direction::Direction};

pub trait Edge:
    Into<Direction>
    + From<Direction>
    + Neg
    + Debug
    + Copy
    + Clone
    + Into<InteriorEdge>
    + Into<ExteriorEdge>
    + Eq
{
    fn as_coord(&self, max: usize) -> Coord;
}
