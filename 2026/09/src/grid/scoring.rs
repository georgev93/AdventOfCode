use std::borrow::Borrow;

use super::Grid;

impl Grid {
    pub fn score(&self) -> u64 {
        score(&self.map)
    }
}

pub fn score<G>(grid: G) -> u64
where
    G: IntoIterator<Item: IntoIterator<Item: Borrow<char>>>,
{
    let mut score = 0usize;
    for (row_num, row) in grid.into_iter().enumerate() {
        for (col_num, c) in row.into_iter().enumerate() {
            let base_value = 1 + (row_num) + (col_num * 1000);
            let trace_value = match c.borrow() {
                '.' => 0,
                '#' => 0,
                '|' => 2,
                '-' => 3,
                'F' => 5,
                '7' => 7,
                'L' => 11,
                'J' => 13,
                other => panic!("Bad input: {other}"),
            };
            score += base_value * trace_value;
        }
    }
    score as u64
}

#[cfg(test)]
mod tests {
    use crate::file_parser::FileParser;

    use crate::grid::tests::grid_from_file;

    use super::*;

    #[test]
    fn scoring() {
        assert_eq!(grid_from_file("data/example2_solved.txt").score(), 50104);
        assert_eq!(grid_from_file("data/example3_solved.txt").score(), 1853455);
    }
}
