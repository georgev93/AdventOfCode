use crate::grid::coords::coord_translater::CoordTranslator;
use crate::grid::coords::{Coord, CoordTriplet};

#[derive(Debug, Clone)]
pub struct OrganizedGrid {
    nodes: Vec<Vec<Option<usize>>>,
    center: usize,
    one: Option<(isize, isize)>,
    two: Option<(isize, isize)>,
    three: Option<(isize, isize)>,
    year: Option<(isize, isize)>,
}

impl OrganizedGrid {
    pub fn new(edge_length: usize) -> Self {
        Self {
            nodes: vec![vec![None; edge_length]; edge_length],
            center: edge_length / 2,
            one: None,
            two: None,
            three: None,
            year: None,
        }
    }

    pub fn get_coord(&self, x: isize, y: isize) -> Option<usize> {
        if x.unsigned_abs() > self.center || y.unsigned_abs() > self.center {
            return None;
        }
        self.nodes[(self.center as isize - y) as usize][(self.center as isize + x) as usize]
    }

    pub fn set_coord(&mut self, value: usize, x: isize, y: isize) {
        match value {
            1 => self.one = Some((x, y)),
            2 => self.two = Some((x, y)),
            3 => self.three = Some((x, y)),
            2026 => self.year = Some((x, y)),
            _ => {}
        };
        self.nodes[(self.center as isize - y) as usize][(self.center as isize + x) as usize] =
            Some(value)
    }

    pub fn insert_if_fits_rel_to_center(
        &mut self,
        value: usize,
        neighbors: &[usize],
        x: isize,
        y: isize,
    ) -> bool {
        let x_diffs = [-1, 0, 1];
        let y_diffs = [-1, 0, 1];
        for x_diff in x_diffs {
            for y_diff in y_diffs {
                if x_diff == 0 && y_diff == 0 {
                    continue;
                }
                if x_diff * y_diff != 0 {
                    continue;
                }
                if let Some(neighbor) = self.get_coord(x + x_diff, y + y_diff)
                    && !neighbors.contains(&neighbor)
                {
                    return false;
                }
            }
        }

        self.set_coord(value, x, y);
        true
    }

    pub fn get_neighbors(&self, x: isize, y: isize) -> Vec<usize> {
        let mut neighbors = Vec::new();
        let coord_deltas = [(-1, 0), (1, 0), (0, -1), (0, 1)];
        for coord_delta in coord_deltas {
            if let Some(neighbor) = self.get_coord(x + coord_delta.0, y + coord_delta.1) {
                neighbors.push(neighbor);
            }
        }
        neighbors
    }

    pub fn get_2026(&self) -> Coord {
        let input_triplet = CoordTriplet::new(&[
            (self.one.unwrap().0, self.one.unwrap().1).into(),
            (self.two.unwrap().0, self.two.unwrap().1).into(),
            (self.three.unwrap().0, self.three.unwrap().1).into(),
        ]);
        let output_triplet =
            CoordTriplet::new(&[(47, 30).into(), (29, 59).into(), (56, 35).into()]);
        let translator = CoordTranslator::new(&input_triplet, &output_triplet);
        translator.convert_coord_forward(&(self.year.unwrap().0, self.year.unwrap().1).into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn instantiation() {
        let mut og = OrganizedGrid::new(5);
        assert_eq!(og.get_coord(0, 0), None);
        assert_eq!(og.get_coord(2, 1), None);
        assert_eq!(og.get_coord(-1, -2), None);
        og.set_coord(10, 0, 0);
        og.set_coord(20, 2, 1);
        og.set_coord(30, -1, -2);
        assert_eq!(og.get_coord(0, 0), Some(10));
        assert_eq!(og.get_coord(2, 1), Some(20));
        assert_eq!(og.get_coord(-1, -2), Some(30));
        assert!(og.insert_if_fits_rel_to_center(12, &[10, 11], -1, 0));
        assert!(og.insert_if_fits_rel_to_center(14, &[12, 11, 30], -1, -1));
        assert_eq!(vec![14, 10], og.get_neighbors(0, -1));
    }
}
