pub mod coord;
pub mod direction;
pub mod edge;
pub mod grid;
pub mod tile;

pub mod file_parser;
use crate::{
    coord::Coord,
    direction::Direction,
    edge::{ExteriorEdge, InteriorEdge},
    file_parser::{FileParser, get_sections},
    grid::Room,
    tile::{DOTTILE, OCTTILE, Tile},
};

pub fn solve_pt1(input_file: &str) -> u64 {
    let sections = get_sections(input_file);
    let mut rooms = vec![];
    let mut basic_tiles: Vec<Tile> = vec![DOTTILE, OCTTILE];
    let mut mundane_tiles: Vec<Tile> = vec![DOTTILE, OCTTILE];
    let mut recursed_tiles: Vec<Tile> = vec![];
    for section in sections {
        rooms.extend(Room::from_section(section));
    }
    // for room in rooms.iter_mut().filter(|r| r.is_mundane) {
    //     let mut room_clone = room.clone();
    //     room_clone.convert_chars_to_tiles(&basic_tiles);
    //     mundane_tiles.push(room_clone.make_into_tile());
    // }
    {
        let mut little_t_mundane = rooms
            .iter()
            .find(|r| r.name == 'T' && r.is_mundane)
            .unwrap()
            .clone();
        little_t_mundane.convert_chars_to_tiles(&mundane_tiles);
        let ltm_tile = little_t_mundane.make_into_tile();
        dbg!(ltm_tile);

        // let ltm_tile = mundane_tiles.iter().find(|t| t.name == 't').unwrap();
        // let ltm_tile = mundane_tiles.iter().find(|t| t.name == 't').unwrap();
        // dbg!(ltm_tile.get_move_cost(
        //     &InteriorEdge {
        //         dir: Direction::North,
        //     },
        //     &InteriorEdge {
        //         dir: Direction::East,
        //     }
        // ));
        // let mut little_t_mundane = rooms
        //     .iter()
        //     .find(|r| r.name == 'T' && !r.is_mundane)
        //     .unwrap()
        //     .clone();
        // little_t_mundane.convert_chars_to_tiles(&mundane_tiles);
        // let ltm_tile = little_t_mundane.make_into_tile();
        // dbg!(ltm_tile);
    }
    // for room in rooms.iter_mut().filter(|r| !r.is_mundane) {
    //     let mut room_clone = room.clone();
    //     room_clone.convert_chars_to_tiles(&mundane_tiles);
    //     recursed_tiles.push(room_clone.make_into_tile());
    // }
    dbg!("AAAAAA");
    // let mut last_tiles = recursed_tiles.clone();
    // dbg!(&mundane_tiles.iter().map(|t| t.name).collect::<String>());
    // dbg!(&last_tiles.iter().map(|t| t.name).collect::<String>());
    // for _ in 0..1 {
    //     let mut local_tiles: Vec<Tile> = vec![];
    //     for room in rooms.iter().filter(|r| !r.is_mundane) {
    //         let mut room_clone = room.clone();
    //         room_clone.convert_chars_to_tiles(&last_tiles);
    //         local_tiles.push(room_clone.make_into_tile());
    //     }
    //     last_tiles = local_tiles;
    // }

    1
}

pub fn solve_pt2(input_file: &str) -> u64 {
    0
}

pub fn solve(input_file: &str) -> (u64, u64) {
    (0, 0)
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE_PT1: u64 = 0;
    const EXAMPLE_PT2: u64 = 0;
    const ACTUAL_PT1: u64 = 0;
    const ACTUAL_PT2: u64 = 0;

    #[test]
    fn example_pts() {
        let my_file = FileParser::new("data/example.txt");
        assert_eq!(solve_pt1(my_file.get_str()), EXAMPLE_PT1);
        // assert_eq!(solve_pt2(my_file.get_str()), EXAMPLE_PT2);
    }

    #[test]
    fn actual_pts() {
        let my_file = FileParser::new("data/input.txt");
        // assert_eq!(solve_pt1(my_file.get_str()), ACTUAL_PT1);
        // assert_eq!(solve_pt2(my_file.get_str()), ACTUAL_PT2);
    }
}
