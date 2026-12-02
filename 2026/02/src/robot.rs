use crate::color::Color;

#[derive(Debug)]
pub struct Robot {
    pub curr_color: Color,
    pub distance: u64,
    seen_r: bool,
    seen_o: bool,
    seen_y: bool,
    seen_g: bool,
    seen_b: bool,
    seen_v: bool,
}

impl Default for Robot {
    fn default() -> Self {
        Self {
            curr_color: Color::R,
            distance: 0,
            seen_r: false,
            seen_o: false,
            seen_y: false,
            seen_g: false,
            seen_b: false,
            seen_v: false,
        }
    }
}

impl Robot {
    pub fn travel(&mut self, new_color: &Color) {
        match new_color {
            Color::R => self.seen_r = true,
            Color::O => self.seen_r = true,
            Color::Y => self.seen_r = true,
            Color::G => self.seen_r = true,
            Color::B => self.seen_r = true,
            Color::V => self.seen_r = true,
        }
        self.distance += *new_color - self.curr_color;
        self.curr_color = *new_color;
    }

    pub fn seen_colors(&self) -> u64 {
        let mut seen_colors = 0;
        if self.seen_r {
            seen_colors += 1;
        }
        if self.seen_o {
            seen_colors += 1;
        }
        if self.seen_y {
            seen_colors += 1;
        }
        if self.seen_g {
            seen_colors += 1;
        }
        if self.seen_b {
            seen_colors += 1;
        }
        if self.seen_v {
            seen_colors += 1;
        }
        seen_colors
    }
}
