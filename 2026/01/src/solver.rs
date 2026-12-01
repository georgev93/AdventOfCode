#[derive(Debug)]
pub struct IDs {
    counts: [u8; 1000],
    highest: [IdCount; 3],
    lowest: [IdCount; 3],
}

#[derive(Debug, Default, Clone, Copy)]
pub struct IdCount {
    id: u64,
    count: u8,
}

impl Default for IDs {
    fn default() -> Self {
        Self {
            counts: [0; 1000],
            highest: [IdCount::default(); 3],
            lowest: [
                IdCount {
                    id: 1000,
                    count: u8::MAX,
                },
                IdCount {
                    id: 1000,
                    count: u8::MAX,
                },
                IdCount {
                    id: 1000,
                    count: u8::MAX,
                },
            ],
        }
    }
}

impl IDs {
    pub fn load(&mut self, id: u64) {
        self.counts[id as usize] += 1;
        let curr_count = self.counts[id as usize];
        if curr_count > self.highest[2].count {
            if self.highest[0].id != id && self.highest[1].id != id && self.highest[2].id != id {
                self.highest[2].count = curr_count;
                self.highest[2].id = id;
            }
            if self.highest[2].count > self.highest[1].count {
                self.highest.swap(2, 1);
            }
            if self.highest[1].count > self.highest[0].count {
                self.highest.swap(1, 0);
            }
        }
    }

    pub fn get_highest_mult(&self) -> u64 {
        self.highest.iter().fold(1u64, |acc, x| acc * x.id)
    }

    pub fn get_lowest_mult(&mut self) -> u64 {
        for (id, &count) in self.counts.iter().enumerate() {
            let count: u8 = count;
            let id: u64 = id as u64;
            if count == 0 {
                continue;
            }
            if count < self.lowest[0].count {
                self.lowest[2] = self.lowest[1];
                self.lowest[1] = self.lowest[0];
                self.lowest[0] = IdCount { id, count };
            } else if count < self.lowest[1].count {
                self.lowest[2] = self.lowest[1];
                self.lowest[1] = IdCount { id, count };
            } else if count < self.lowest[2].count {
                self.lowest[2] = IdCount { id, count };
            }
        }
        self.lowest.iter().fold(1u64, |acc, x| acc * x.id)
    }
}

pub fn solver(input_file: &str) -> u64 {
    let mut counts = [0u8; 1000];
    let mut highest = (0, 0);
    let mut second_highest = (0, 0);
    let mut third_highest = (0, 0);
    for line in input_file.lines() {
        let num: usize = line.parse().unwrap();
        counts[num] += 1;
        let curr_num_count = counts[num];
        if counts[num] > third_highest.1
            && highest.0 != num
            && second_highest.0 != num
            && third_highest.0 != num
        {
            third_highest.1 = counts[num];
            third_highest.0 = num;
        }
        if third_highest.1 > second_highest.1 {
            std::mem::swap(&mut second_highest, &mut third_highest);
        }
        if second_highest.1 > highest.1 {
            std::mem::swap(&mut highest, &mut second_highest);
        }
    }
    (highest.0 * second_highest.0 * third_highest.0) as u64
}
