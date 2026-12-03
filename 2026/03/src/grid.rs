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
    fn is_tree_at(&self, x: usize, y: usize) -> bool {
        self.trees[y][x]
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

    fn squares_with_top_left_at(&self, x: usize, y: usize) -> u64 {
        if !self.is_tree_at(x, y) {
            return 0;
        }
        let mut sq_count = 0;
        let remaining_width = self.width - x - 1;
        let remaining_height = self.height - y - 1;
        let biggest_square_length = remaining_width.min(remaining_height);
        for sq_len in 1..=biggest_square_length {
            let x2 = x + sq_len;
            let y2 = y + sq_len;
            // println!("Examining ({x}, {y}), ({x2}, {y}), ({x}, {y2}), ({x2}, {y2})");
            if self.is_rectangle((x, x2), (y, y2)) {
                // println!("valid sq");
                sq_count += 1;
            }
        }
        sq_count
    }

    fn rectangles_with_top_left_at(&self, x: usize, y: usize) -> u64 {
        if !self.is_tree_at(x, y) {
            return 0;
        }
        let mut rec_count = 0;
        for x2 in x + 1..self.width {
            for y2 in y + 1..self.height {
                if self.is_rectangle((x, x2), (y, y2)) {
                    // println!(
                    //     "Rectangle found at ({x}, {y}), ({x2}, {y}), ({x}, {y2}), ({x2}, {y2})"
                    // );
                    rec_count += 1;
                }
            }
        }
        rec_count
    }

    fn is_rectangle(&self, xs: (usize, usize), ys: (usize, usize)) -> bool {
        self.is_tree_at(xs.0, ys.0)
            && self.is_tree_at(xs.1, ys.0)
            && self.is_tree_at(xs.0, ys.1)
            && self.is_tree_at(xs.1, ys.1)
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
        assert!(grid.is_tree_at(2, 3));
        assert!(grid.is_rectangle((0, 4), (0, 4)));
        assert_eq!(grid.rectangles_with_top_left_at(0, 0), 1);
        assert_eq!(grid.num_of_squares(), 1);
    }
}
