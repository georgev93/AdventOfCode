use crate::coord::Coord;
use crate::grid::Walker;
use crate::grid::scoring::score;

impl Walker<'_> {
    pub fn score(&self) -> u64 {
        let walked_iter = (0..self.grid.size)
            .map(move |r| (0..self.grid.size).map(move |c| self.get_tile(&Coord { x: c, y: r })));

        score(walked_iter)
    }

    pub fn print(&self) {
        for (y, line) in self.visited.iter().enumerate() {
            let mut out_string = String::new();
            for (x, c) in line.iter().enumerate() {
                // out_string += &String::from(self.get_tile(&Coord { x, y }));

                // out_string += &String::from(self.visited[y][x].unwrap_or(' '));

                // if self.pos.y == y && self.pos.x == x {
                //     out_string += "*";
                // } else {
                //     out_string += &String::from(self.get_tile(&Coord { x, y }));
                // }

                if self.pos.y == y && self.pos.x == x {
                    out_string += "*";
                } else {
                    out_string += &String::from(self.visited[y][x].unwrap_or(' '));
                }
            }
            println!("{}", out_string);
        }
        println!();
    }
}
