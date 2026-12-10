mod coord;
mod crystal_lake;
mod direction;
mod multi_walker;
mod walker;

pub mod file_parser;
use crate::coord::Coord;
use crate::multi_walker::{MultiWalkResult, MultiWalker};
use crate::{
    file_parser::{FileParser, str_split_at_blank_lines},
    walker::WalkResult,
};
use crystal_lake::CrystalLake;

pub fn solve_pt1(input_file: &str) -> u64 {
    let lakes = str_split_at_blank_lines(input_file)
        .into_iter()
        .map(CrystalLake::from)
        .collect::<Vec<_>>();

    let mut lake_score = vec![0u64; lakes.len()];
    for (lake_num, lake) in lakes.iter().enumerate() {
        for walker in lake.get_walkers().iter_mut() {
            loop {
                if walker.walk() == WalkResult::AtShelter {
                    lake_score[lake_num] += walker.distance_traveled as u64;
                    break;
                }
            }
        }
    }
    lake_score.iter().product()
}

pub fn solve_pt2(input_file: &str) -> u64 {
    let mut lakes = str_split_at_blank_lines(input_file)
        .into_iter()
        .map(CrystalLake::from)
        .collect::<Vec<_>>();

    let mut lake_score = vec![0u64; lakes.len()];
    let mut walked_tiles_per_lake: Vec<Vec<Coord>> = vec![Vec::new(); lakes.len()];
    for (lake_num, lake) in lakes.iter_mut().enumerate() {
        for walker in lake.get_walkers().iter_mut() {
            loop {
                if walker.walk() == WalkResult::AtShelter {
                    lake_score[lake_num] += walker.distance_traveled as u64;
                    walked_tiles_per_lake[lake_num].extend(&walker.visited);
                    break;
                }
            }
        }
    }
    for (i, walked_tiles) in walked_tiles_per_lake.into_iter().enumerate() {
        lakes[i].record_walked_tiles(&walked_tiles);
    }
    // for lake in lakes {
    //     let mut multi_walker = MultiWalker::from(&lake);
    //     for _ in 0..2 {
    //         multi_walker.progress();
    //         dbg!(&multi_walker);
    //     }
    // }
    let mut multi_lake_walker = MultiWalker::from(&lakes[0]);
    dbg!(&lakes[0]);
    // while multi_lake_walker.progress() != MultiWalkResult::Finished {}
    for _ in 0..12 {
        multi_lake_walker.progress();
        // dbg!("New iteration");
        // dbg!(&multi_lake_walker);
    }
    dbg!(&multi_lake_walker);
    dbg!(multi_lake_walker.get_num_of_children());
    // dbg!(&multi_lake_walker);
    // dbg!(multi_lake_walker.steps);
    1
}

pub fn solve(input_file: &str) -> (u64, u64) {
    (0, 0)
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE_PT1: u64 = 48384;
    const EXAMPLE_PT2: u64 = 0;
    const ACTUAL_PT1: u64 = 56958648320;
    const ACTUAL_PT2: u64 = 0;

    // #[test]
    // fn example() {
    //     let my_file = FileParser::new("data/example.txt");
    //     let (part_1, part_2) = solve(my_file.get_str());
    //     assert_eq!(part_1, EXAMPLE_PT1);
    //     assert_eq!(part_2, EXAMPLE_PT2);
    // }

    #[test]
    fn example_pts() {
        let my_file = FileParser::new("data/example.txt");
        assert_eq!(solve_pt1(my_file.get_str()), EXAMPLE_PT1);
        assert_eq!(solve_pt2(my_file.get_str()), EXAMPLE_PT2);
    }

    // #[test]
    // fn actual() {
    //     let my_file = FileParser::new("data/input.txt");
    //     let (part_1, part_2) = solve(my_file.get_str());
    //     assert_eq!(part_1, ACTUAL_PT1);
    //     assert_eq!(part_2, ACTUAL_PT2);
    // }

    #[test]
    fn actual_pts() {
        let my_file = FileParser::new("data/input.txt");
        assert_eq!(solve_pt1(my_file.get_str()), ACTUAL_PT1);
        // assert_eq!(solve_pt2(my_file.get_str()), ACTUAL_PT2);
    }
}
