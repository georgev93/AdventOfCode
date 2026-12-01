use std::collections::HashMap;

use nohash_hasher::{BuildNoHashHasher, NoHashHasher};
use rustc_hash::FxBuildHasher;

#[derive(Debug, Default)]
pub struct IDs {
    map: HashMap<u64, u8, FxBuildHasher>,
    sorted: Vec<u64>,
}

impl IDs {
    pub fn load(&mut self, id: u64) {
        if let Some(id_count) = self.map.get_mut(&id) {
            *id_count += 1;
        } else {
            self.map.insert(id, 1);
        }
    }

    pub fn sort(&mut self) {
        let mut map_copy = self.map.iter().collect::<Vec<_>>();
        map_copy.sort_unstable_by_key(|(_, count)| *count);
        self.sorted = map_copy.into_iter().map(|(&id, _)| id).collect::<Vec<_>>();
    }

    pub fn get_highest_mult(&mut self) -> u64 {
        self.sorted.last_chunk::<3>().unwrap().iter().product()
    }

    pub fn get_lowest_mult(&mut self) -> u64 {
        self.sorted.first_chunk::<3>().unwrap().iter().product()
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
