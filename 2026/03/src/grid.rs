use std::fmt::Debug;

pub struct Grid {
    trees: Vec<Vec<bool>>,
    width: usize,
    height: usize,
}

impl Debug for Grid {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        writeln!(f, "{} x {} grid (width x height)", self.width, self.height)?;
        for line in &self.trees {
            let mut print_line = String::with_capacity(line.len());
            for coord in line {
                if *coord {
                    print_line.push('#');
                } else {
                    print_line.push('.');
                }
            }
            writeln!(f, "{}", print_line)?;
        }
        Ok(())
    }
}

impl From<&str> for Grid {
    fn from(value: &str) -> Self {
        let value = value.trim_ascii_end().as_bytes();
        let mut grid = Vec::with_capacity(200);
        let mut curr_line = Vec::with_capacity(200);
        let mut i = 0;
        while i < value.len() {
            match value[i] {
                b'.' => curr_line.push(false),
                b'#' => curr_line.push(true),
                b'\n' => {
                    grid.push(curr_line.clone());
                    curr_line.clear();
                }
                c => panic!("Bad input! {c}"),
            }
            i += 1;
        }
        grid.push(curr_line.clone());
        Self {
            width: curr_line.len(),
            height: grid.len(),
            trees: grid,
        }
    }
}

impl Grid {
    fn is_tree_at(&self, x: isize, y: isize) -> Option<bool> {
        if x.is_negative() || y.is_negative() {
            return None;
        }
        let x = x as usize;
        let y = y as usize;
        if x >= self.width || y >= self.height {
            None
        } else {
            Some(self.trees[y][x])
        }
    }

    pub fn num_of_squares(&self) -> u64 {
        let mut counter = 0;
        for x in 0..self.width {
            for y in 0..self.height {
                counter += self.squares_with_top_left_at(x, y);
            }
        }
        counter
    }

    pub fn num_of_rot_squares(&self) -> u64 {
        let mut counter = 0;
        for x in 0..self.width {
            for y in 0..self.height {
                counter += self.rot_squares_with_top_at(x, y);
            }
        }
        counter
    }

    fn squares_with_top_left_at(&self, x: usize, y: usize) -> u64 {
        if !self.is_tree_at(x as isize, y as isize).unwrap() {
            return 0;
        }
        let mut sq_count = 0;
        let remaining_width = self.width - x - 1;
        let remaining_height = self.height - y - 1;
        let biggest_square_length = remaining_width.min(remaining_height);
        for sq_len in 1..=biggest_square_length {
            let x2 = (x + sq_len) as isize;
            let y2 = (y + sq_len) as isize;
            // println!("Examining ({x}, {y}), ({x2}, {y}), ({x}, {y2}), ({x2}, {y2})");
            if self.is_rectangle((x as isize, x2), (y as isize, y2)) {
                // println!("valid sq");
                sq_count += 1;
            }
        }
        sq_count
    }

    fn rot_squares_with_top_at(&self, x: usize, y: usize) -> u64 {
        if !self.is_tree_at(x as isize, y as isize).unwrap() {
            return 0;
        }
        let mut rot_sq_count = 0;
        let max_length = (self.width - x).min(self.height - y);
        for x_delta in 1..(self.width - x).min(max_length + x) {
            for y_delta in 0..(self.height - y).saturating_sub(x_delta) {
                // for x_delta in 1..(self.width - x) {
                //     for y_delta in 0..(self.height - y) {
                if self.is_rot_square(x as isize, y as isize, x_delta as isize, y_delta as isize) {
                    // println!("valid sq");
                    rot_sq_count += 1;
                }
            }
        }
        rot_sq_count
    }

    fn is_rot_square(&self, x: isize, y: isize, x_delta: isize, y_delta: isize) -> bool {
        let coord_2 = (x + x_delta, y + y_delta);
        let coord_3 = (x + x_delta - y_delta, y + x_delta + y_delta);
        let coord_4 = (x - y_delta, y + x_delta);
        // dbg!(xs, ys);
        // dbg!(x_diff);
        // dbg!(y_diff);
        // dbg!(&coord_1);
        // dbg!(&coord_2);
        // dbg!(&coord_3);
        // dbg!(&coord_4);
        // dbg!(self.is_tree_at(coord_2.0, coord_2.1));
        // dbg!(self.is_tree_at(coord_3.0, coord_3.1));
        // dbg!(self.is_tree_at(coord_4.0, coord_4.1));
        self.is_tree_at(coord_2.0, coord_2.1).unwrap_or(false)
            && self.is_tree_at(coord_3.0, coord_3.1).unwrap_or(false)
            && self.is_tree_at(coord_4.0, coord_4.1).unwrap_or(false)
    }

    fn is_rectangle(&self, xs: (isize, isize), ys: (isize, isize)) -> bool {
        self.is_tree_at(xs.1, ys.0).unwrap_or(false)
            && self.is_tree_at(xs.0, ys.1).unwrap_or(false)
            && self.is_tree_at(xs.1, ys.1).unwrap_or(false)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn instantiation() {
        let grid = Grid::from(
            r"#...#
.....
.....
..#..
#...#",
        );
        dbg!(&grid);
        assert_eq!(grid.width, 5);
        assert_eq!(grid.height, 5);
        assert!(grid.is_tree_at(2, 3).unwrap());
        assert!(grid.is_rectangle((0, 4), (0, 4)));
        // assert_eq!(grid.rectangles_with_top_left_at(0, 0), 1);
        assert_eq!(grid.num_of_squares(), 1);
    }

    #[test]
    fn rot_square() {
        let grid = Grid::from(
            r".#...
....#
.....
#....
...#.",
        );
        dbg!(&grid);
        assert_eq!(grid.width, 5);
        assert_eq!(grid.height, 5);
        assert!(grid.is_rot_square(1, 0, 3, 1));
        assert_eq!(grid.rot_squares_with_top_at(1, 0), 1);
        assert_eq!(grid.num_of_rot_squares(), 1);
        // assert_eq!(grid.rectangles_with_top_left_at(0, 0), 1);
        // assert_eq!(grid.num_of_squares(), 1);
    }
}
