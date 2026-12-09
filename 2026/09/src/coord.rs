use std::collections::HashMap;

pub struct Coord {
    pub x: isize,
    pub y: isize,
}

pub struct Grid {
    map: Vec<Vec<char>>,
    width: usize,
    height: usize,
}

impl<T: AsRef<str>> From<T> for Grid {
    fn from(value: T) -> Self {
        let value_lines = value
            .as_ref()
            .trim_ascii_end()
            .lines()
            .map(|l| l.chars().collect::<Vec<char>>())
            .collect::<Vec<_>>();
        let height = value_lines.len();
        let width = value_lines[0].len();

        Self {
            map: value_lines,
            width,
            height,
        }
    }
}

impl Grid {
    fn score(&self) -> u64 {
        let mut score = 0usize;
        for (row_num, row) in self.map.iter().enumerate() {
            for (col_num, c) in row.iter().enumerate() {
                let base_value = 1 + (row_num) + (col_num * 1000);
                let trace_value = match c {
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
                dbg!(c);
                dbg!(base_value);
                dbg!(trace_value);
                score += base_value * trace_value;
            }
        }
        score as u64
    }
}

#[cfg(test)]
mod tests {
    use crate::file_parser::FileParser;

    use super::*;

    #[test]
    fn scoring() {
        let ex2_file = FileParser::new("data/example2_solved.txt");
        let ex2: Grid = ex2_file.get_str().into();
        assert_eq!(ex2.score(), 50104);

        let ex3_file = FileParser::new("data/example3_solved.txt");
        let ex3: Grid = ex3_file.get_str().into();
        assert_eq!(ex3.score(), 1853455);
    }
}
