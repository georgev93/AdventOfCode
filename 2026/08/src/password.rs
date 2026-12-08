use std::range::Range;

pub const PT2_ADD: usize = 100_000_000_000_000;

#[derive(Debug)]
pub struct PasswordGen {
    seed: String,
    start: u64,
    length: u64,
    password_space: String,
    growth_starting_point_counter: usize,
}

impl PasswordGen {
    pub fn new(seed: impl Into<String>, start: u64, length: u64) -> Self {
        let seed = seed.into();
        let mut password_space = String::new();
        password_space += &seed;
        Self {
            seed,
            start,
            length,
            password_space,
            growth_starting_point_counter: 0,
        }
    }

    pub fn grow_password_space(&mut self) {
        let sub_start = self.growth_starting_point_counter;
        let sub_length = self.growth_starting_point_counter + 1;
        let sub_stop = sub_start + sub_length;
        let substr = unsafe {
            self.password_space
                .get_unchecked(sub_start..sub_stop)
                .to_owned()
        };
        self.password_space += &(substr.chars().rev().collect::<String>());
        self.growth_starting_point_counter += 1;
    }

    pub fn get_password(&mut self) -> String {
        let mut password = String::with_capacity(self.length as usize);
        for i in 0..(self.length as usize) {
            password.push(self.get_password_char(self.start as usize + i - 1));
        }
        password
    }

    pub fn get_password_pt2(&mut self) -> String {
        let mut password = String::with_capacity(self.length as usize);
        for i in 0..(self.length as usize) {
            password.push(self.get_password_char(self.start as usize + PT2_ADD + i - 1));
        }
        password
    }

    pub fn get_password_char(&mut self, idx: usize) -> char {
        while self.password_space.len() < idx + 1 {
            self.grow_password_space();
        }
        self.password_space.chars().nth(idx).unwrap()
    }

    // pub fn get_password_pt2(&mut self) -> String {
    //     while self.password_space.len() < (self.start + self.length + 1) as usize {
    //         self.grow_password_space();
    //     }
    //     let sub_start = (self.start - 1) as usize;
    //     let sub_stop = (self.start + self.length - 1) as usize;
    //     self.password_space
    //         .get(sub_start..sub_stop)
    //         .unwrap()
    //         .to_owned()
    // }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example() {
        let mut generator = PasswordGen::new("abcde", 60, 8);
        assert_eq!(generator.get_password(), "dceacbed");
    }

    #[test]
    fn example_pt2() {
        let mut generator = PasswordGen::new("abcde", 60, 8);
        let pt2 = generator.get_password_pt2();
        dbg!(&generator);
        assert_eq!(generator.get_password_pt2(), "edebcaac");
    }
}

// 0
// 1
// 2
// 3
// 4
// 5
// 6
// 7
//
// 0 - 8
// 2 - 8
// 1 - 8
// 4 - 8
// 3
// 2
// 6
// 5
// 4
// 3
//
//
// Needed Lengths
// 8 +
