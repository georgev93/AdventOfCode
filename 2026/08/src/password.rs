use std::range::Range;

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
        let mut password_space = String::with_capacity((start + length + 1) as usize);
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
        while self.password_space.len() < (self.start + self.length + 1) as usize {
            self.grow_password_space();
        }
        // for _ in 0..5 {
        //     self.grow_password_space();
        // }
        // self.grow_password_space();
        // self.grow_password_space();
        // self.grow_password_space();
        // self.grow_password_space();
        // self.grow_password_space();
        // self.grow_password_space();
        // self.grow_password_space();
        // self.grow_password_space();
        // self.grow_password_space();
        // self.grow_password_space();
        // self.grow_password_space();
        // self.grow_password_space();
        dbg!(&self);
        let sub_start = (self.start - 1) as usize;
        let sub_stop = (self.start + self.length - 1) as usize;
        self.password_space
            .get(sub_start..sub_stop)
            .unwrap()
            .to_owned()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example() {
        let mut generator = PasswordGen::new("abcde", 60, 8);
        assert_eq!(generator.get_password(), "dceacbed");
    }

    // #[test]
    // fn example_pt2() {
    //     let mut generator = PasswordGen::new("abcde", 60, 8);
    //     assert_eq!(generator.get_pt2_password(), "edebcaac");
    // }
}

// 0 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20 21 22 23
// 0 1 2 3 4 5 6 7 8 0  1  0  2  1  0  3  2  1  0  4  3  2  1  0
