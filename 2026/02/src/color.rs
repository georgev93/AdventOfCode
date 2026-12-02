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
        u8::from(self).cmp(&u8::from(other))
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

pub fn parse_str(pattern: impl AsRef<[u8]>) -> Vec<Color> {
    let pattern = pattern.as_ref().trim_ascii_end();
    let mut output = Vec::with_capacity(pattern.len());
    for c in pattern {
        output.push(c.into());
    }
    output
}

pub fn optimize_program(pattern: &[Color]) -> Vec<Color> {
    let mut new = Vec::from(pattern);
    new.sort();
    new.reverse();
    dbg!(&new);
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
