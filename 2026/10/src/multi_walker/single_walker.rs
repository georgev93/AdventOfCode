use crate::{coord::Coord, crystal_lake::CrystalLake, direction::Direction};

#[derive(Debug, Clone)]
pub struct SingleWalker<'a> {
    pub position: Coord,
    pub visited: Vec<Coord>,
    lake: &'a CrystalLake,
}

impl<'a> SingleWalker<'a> {
    pub fn new(lake: &'a CrystalLake, start: Coord) -> Self {
        Self {
            position: start,
            visited: vec![],
            lake,
        }
    }

    pub fn has_already_walked(&self, coord: Coord) -> bool {
        self.visited.contains(&coord)
    }

    pub fn get_walked_directions(&self) -> Vec<Direction> {
        self.lake.available_walked_directions_at(self.position)
    }

    pub fn walk(&mut self, dir: &Direction) {
        let Some(new_coord) = self
            .lake
            .get_coord_from_direction(self.position, dir.to_owned())
        else {
            return;
        };
        if !self.lake.is_walkable_tile(new_coord) {
            return;
        }
        self.visited.push(self.position);
        self.position = new_coord;
    }

    pub fn is_on_walked_tile(&self) -> bool {
        self.lake.is_walkable_tile(self.position)
    }

    pub fn is_on_previously_visited_tile(&self) -> bool {
        self.visited.contains(&self.position)
    }

    pub fn is_sheltered(&self) -> bool {
        self.lake.is_shelter(self.position)
    }

    pub fn backtrack(&mut self, backtrack_amount: usize) {
        debug_assert!(backtrack_amount > 0);
        self.visited
            .truncate(self.visited.len().saturating_sub(backtrack_amount - 1));
        self.position = self.visited.pop().unwrap();
    }
}
