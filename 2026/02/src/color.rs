use std::ops::Sub;

#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub enum Color {
    R,
    O,
    Y,
    G,
    B,
    V,
}

impl Ord for Color {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        u8::from(other).cmp(&u8::from(self))
    }
}

impl PartialOrd for Color {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl From<&u8> for Color {
    fn from(value: &u8) -> Self {
        match value {
            b'r' => Color::R,
            b'o' => Color::O,
            b'y' => Color::Y,
            b'g' => Color::G,
            b'b' => Color::B,
            b'v' => Color::V,
            _ => panic!("Bad Input"),
        }
    }
}

impl From<&Color> for i64 {
    fn from(value: &Color) -> Self {
        match value {
            Color::R => 0,
            Color::O => 1,
            Color::Y => 2,
            Color::G => 3,
            Color::B => 4,
            Color::V => 5,
        }
    }
}

impl From<&Color> for u8 {
    fn from(value: &Color) -> Self {
        match *value {
            Color::R => 6,
            Color::O => 1,
            Color::Y => 2,
            Color::G => 3,
            Color::B => 4,
            Color::V => 5,
        }
    }
}

impl Sub for Color {
    type Output = u64;

    fn sub(self, rhs: Self) -> Self::Output {
        let self_value: i64 = i64::from(&self);
        let rhs_value: i64 = i64::from(&rhs);
        let diff = self_value - rhs_value;
        if diff <= 0 {
            (diff + 6) as u64
        } else {
            diff as u64
        }
    }
}

pub fn parse_str(pattern: impl AsRef<[u8]>) -> (Vec<Color>, u64) {
    let pattern = pattern.as_ref().trim_ascii_end();
    let mut output = Vec::with_capacity(pattern.len());
    let mut o_seen = false;
    let mut y_seen = false;
    let mut g_seen = false;
    let mut b_seen = false;
    let mut v_seen = false;
    for c in pattern {
        let color = match c {
            b'r' => Color::R,
            b'o' => {
                o_seen = true;
                Color::O
            }
            b'y' => {
                y_seen = true;
                Color::Y
            }
            b'g' => {
                g_seen = true;
                Color::G
            }
            b'b' => {
                b_seen = true;
                Color::B
            }
            b'v' => {
                v_seen = true;
                Color::V
            }
            _ => panic!("Bad Input"),
        };
        output.push(color);
    }
    let mut raw_subtract = 0;
    if o_seen {
        if y_seen {
            raw_subtract += 1;
        } else if g_seen {
            raw_subtract += 2;
        } else if b_seen {
            raw_subtract += 3;
        } else if v_seen {
            raw_subtract += 4;
        } else {
            raw_subtract += 5;
        }
    }
    if y_seen {
        if g_seen {
            raw_subtract += 1;
        } else if b_seen {
            raw_subtract += 2;
        } else if v_seen {
            raw_subtract += 3;
        } else {
            raw_subtract += 4;
        }
    }
    if g_seen {
        if b_seen {
            raw_subtract += 1;
        } else if v_seen {
            raw_subtract += 2;
        } else {
            raw_subtract += 3;
        }
    }
    if b_seen {
        if v_seen {
            raw_subtract += 1;
        } else {
            raw_subtract += 2;
        }
    }
    if v_seen {
        raw_subtract += 1;
    }
    (output, raw_subtract)
}

pub fn optimize_program(pattern: &[Color]) -> Vec<Color> {
    let mut new = Vec::from(pattern);
    new.sort();
    new
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn color_diff() {
        assert_eq!(Color::R - Color::R, 6);
        assert_eq!(Color::O - Color::R, 1);
    }
}
