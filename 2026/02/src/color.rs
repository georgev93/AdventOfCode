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

#[derive(Debug)]
pub struct ColorParser {
    chars_seen: [bool; b'z' as usize],
    len: usize,
}

impl Default for ColorParser {
    fn default() -> Self {
        Self {
            chars_seen: [false; b'z' as usize],
            len: 0,
        }
    }
}

impl ColorParser {
    pub fn parse_str(&mut self, pattern: impl AsRef<[u8]>) -> Vec<Color> {
        let pattern = pattern.as_ref().trim_ascii_end();
        self.len = pattern.len();
        let mut output = Vec::with_capacity(pattern.len());
        let mut i = 0;
        while i < self.len {
            let c = pattern[i];
            self.chars_seen[c as usize] = true;
            let color = match c {
                b'r' => Color::R,
                b'o' => Color::O,
                b'y' => Color::Y,
                b'g' => Color::G,
                b'b' => Color::B,
                b'v' => Color::V,
                _ => panic!("Bad Input"),
            };
            output.push(color);
            i += 1;
        }

        output
    }

    pub fn get_optimized_distance(&self) -> u64 {
        let mut raw_subtract = 0;
        let mut dec_table: Vec<i64> = Vec::with_capacity(7);
        dec_table.push(6);
        if self.chars_seen[b'v' as usize] {
            dec_table.push(5);
        }
        if self.chars_seen[b'b' as usize] {
            dec_table.push(4);
        }
        if self.chars_seen[b'g' as usize] {
            dec_table.push(3);
        }
        if self.chars_seen[b'y' as usize] {
            dec_table.push(2);
        }
        if self.chars_seen[b'o' as usize] {
            dec_table.push(1);
        }

        for idx in 1..dec_table.len() {
            raw_subtract += (dec_table[idx - 1] - dec_table[idx]) as u64;
        }

        (self.len as u64) * 6 - raw_subtract
    }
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
