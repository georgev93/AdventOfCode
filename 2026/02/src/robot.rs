use crate::color::Color;

#[derive(Debug)]
pub struct Robot {
    pub curr_color: Color,
    pub distance: u64,
}

impl Default for Robot {
    fn default() -> Self {
        Self {
            curr_color: Color::R,
            distance: 0,
        }
    }
}

impl Robot {
    pub fn travel(&mut self, new_color: &Color) {
        self.distance += *new_color - self.curr_color;
        self.curr_color = *new_color;
    }
}
