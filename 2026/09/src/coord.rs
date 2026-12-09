use std::default;

use rustc_hash::FxHashSet;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Coord {
    pub x: usize,
    pub y: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Possibility {
    Must,
    Maybe,
    No,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Possibilities {
    pub n: Possibility,
    pub e: Possibility,
    pub s: Possibility,
    pub w: Possibility,
}

impl Possibilities {
    fn connection_needed(&self) -> bool {
        let mut must = 0;
        let mut no = 0;
        let dirs = [&self.n, &self.e, &self.s, &self.w];
        for dir in dirs {
            match dir {
                Possibility::No => no += 1,
                Possibility::Must => must += 1,
                Possibility::Maybe => {}
            }
        }
        must > 0 || no == 2
    }
}

#[derive(Clone)]
pub struct Grid {
    map: Vec<Vec<char>>,
    size: usize,
    burnt: FxHashSet<Coord>,
    needs_connection: FxHashSet<Coord>,
}

impl PartialEq for Grid {
    fn eq(&self, other: &Self) -> bool {
        self.map == other.map
    }
}

impl Eq for Grid {}

impl std::fmt::Debug for Grid {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        writeln!(f, "{} x {} grid", self.size, self.size)?;
        for line in &self.map {
            let line_as_string: String = line.iter().collect();
            writeln!(f, "{}", line_as_string)?;
        }
        for coord in &self.needs_connection {
            writeln!(f, "({}, {})", coord.x, coord.y)?;
        }
        Ok(())
    }
}

impl<T: AsRef<str>> From<T> for Grid {
    fn from(value: T) -> Self {
        let mut burnt = FxHashSet::<Coord>::default();
        let map = value
            .as_ref()
            .trim_ascii_end()
            .lines()
            .map(|l| l.chars().collect::<Vec<char>>())
            .collect::<Vec<_>>();
        let size = map.len();
        for (y, row) in map.iter().enumerate() {
            for (x, c) in row.iter().enumerate() {
                if c == &'.' {
                    burnt.insert(Coord { x, y });
                }
            }
        }

        let mut ret_val = Self {
            map,
            size,
            burnt: burnt.clone(),
            needs_connection: FxHashSet::default(),
        };

        let mut needs_connection = FxHashSet::default();
        for coord in burnt {
            if let Some(possibilities) = ret_val.get_possibilities(coord.x, coord.y)
                && possibilities.connection_needed()
            {
                needs_connection.insert(coord);
            }
        }

        ret_val.needs_connection = needs_connection;

        ret_val
    }
}

impl Grid {
    pub fn score(&self) -> u64 {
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
                score += base_value * trace_value;
            }
        }
        score as u64
    }

    fn get_possibilities(&self, x: usize, y: usize) -> Option<Possibilities> {
        let curr_char = self.map[y][x];
        if curr_char != '.' {
            return None;
        }
        let north_possibility: Possibility = if y == 0 {
            Possibility::No
        } else {
            match self.map[y - 1][x] {
                '|' | '7' | 'F' => Possibility::Must,
                '.' => Possibility::Maybe,
                '#' | '-' | 'L' | 'J' => Possibility::No,
                other => panic!("Other char encountered: {other}"),
            }
        };
        let west_possibility: Possibility = if x == 0 {
            Possibility::No
        } else {
            match self.map[y][x - 1] {
                '-' | 'L' | 'F' => Possibility::Must,
                '.' => Possibility::Maybe,
                '#' | '|' | '7' | 'J' => Possibility::No,
                other => panic!("Other char encountered: {other}"),
            }
        };
        let south_possibility: Possibility = if y >= self.size - 1 {
            Possibility::No
        } else {
            match self.map[y + 1][x] {
                '|' | 'L' | 'J' => Possibility::Must,
                '.' => Possibility::Maybe,
                '#' | '-' | '7' | 'F' => Possibility::No,
                other => panic!("Other char encountered: {other}"),
            }
        };
        let east_possibility: Possibility = if x >= self.size - 1 {
            Possibility::No
        } else {
            match self.map[y][x + 1] {
                '-' | '7' | 'J' => Possibility::Must,
                '.' => Possibility::Maybe,
                '#' | '|' | 'F' | 'L' => Possibility::No,
                other => panic!("Other char encountered: {other}"),
            }
        };
        Some(Possibilities {
            n: north_possibility,
            e: east_possibility,
            s: south_possibility,
            w: west_possibility,
        })
    }

    fn evaluate_tile(&mut self, x: usize, y: usize) -> bool {
        use Possibility::*;
        let Some(possibilities) = self.get_possibilities(x, y) else {
            return false;
        };
        let possibility_tuple = (
            possibilities.n,
            possibilities.e,
            possibilities.s,
            possibilities.w,
        );
        let new_char: Option<char> = match possibility_tuple {
            (Must, Must, _, _) | (_, _, No, No) => Some('L'),
            (Must, _, Must, _) | (_, No, _, No) => Some('|'),
            (Must, _, _, Must) | (_, No, No, _) => Some('J'),
            (_, Must, Must, _) | (No, _, _, No) => Some('F'),
            (_, Must, _, Must) | (No, _, No, _) => Some('-'),
            (_, _, Must, Must) | (No, No, _, _) => Some('7'),
            (_, _, _, _) => None,
        };
        let Some(new_char) = new_char else {
            return false;
        };
        if possibilities.n != Possibility::No && self.burnt.contains(&Coord { x, y: y - 1 }) {
            self.needs_connection.insert(Coord { x, y: y - 1 });
        }
        if possibilities.e != Possibility::No && self.burnt.contains(&Coord { x: x + 1, y }) {
            self.needs_connection.insert(Coord { x: x + 1, y });
        }
        if possibilities.s != Possibility::No && self.burnt.contains(&Coord { x, y: y + 1 }) {
            self.needs_connection.insert(Coord { x, y: y + 1 });
        }
        if possibilities.w != Possibility::No && self.burnt.contains(&Coord { x: x - 1, y }) {
            self.needs_connection.insert(Coord { x: x - 1, y });
        }
        self.map[y][x] = new_char;
        self.burnt.remove(&Coord { x, y });
        self.needs_connection.remove(&Coord { x, y });
        true
    }

    pub fn deduce_once(&mut self) -> bool {
        let mut ret_val = false;
        let needs_connection_clone = self.needs_connection.clone();
        for coord in needs_connection_clone {
            ret_val |= self.evaluate_tile(coord.x, coord.y);
        }
        ret_val
    }

    pub fn deduce(&mut self) {
        while self.deduce_once() {}
    }
}

#[cfg(test)]
mod tests {
    use crate::file_parser::FileParser;

    use super::*;

    fn grid_from_file(file_name: impl AsRef<str>) -> Grid {
        let file = FileParser::new(file_name.as_ref());
        Grid::from(file.get_str())
    }

    #[test]
    fn scoring() {
        assert_eq!(grid_from_file("data/example2_solved.txt").score(), 50104);
        assert_eq!(grid_from_file("data/example3_solved.txt").score(), 1853455);
    }

    #[test]
    fn grid_conversion() {
        let mut ex1 = grid_from_file("data/example1.txt");
        ex1.deduce();
        assert_eq!(ex1, grid_from_file("data/example1_solved.txt"));

        let mut ex3 = grid_from_file("data/example3.txt");
        ex3.deduce();
        assert_eq!(ex3, grid_from_file("data/example3_solved.txt"));
    }
}
