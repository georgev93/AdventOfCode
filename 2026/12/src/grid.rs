use crate::tile::Tile;

#[derive(Debug)]
pub enum GridType {
    Char(Vec<Vec<char>>),
    Tile(Vec<Vec<&'static Tile>>),
}

#[derive(Debug)]
pub struct Room {
    name: char,
    is_mundane: bool,
    grid: GridType,
}

impl Room {
    pub fn from_section(input: &str) -> [Room; 2] {
        let subsections = input.split("\n\n").collect::<Vec<_>>();
        let name: char = subsections[0].as_bytes()[6] as char;
        let recursive_grid = Self::char_grid_from_str(subsections[1]);
        let mundane_grid = Self::char_grid_from_str(subsections[2]);
        [
            Self {
                name: name.to_owned(),
                is_mundane: false,
                grid: GridType::Char(recursive_grid),
            },
            Self {
                name: name.to_owned(),
                is_mundane: true,
                grid: GridType::Char(mundane_grid),
            },
        ]
    }

    fn char_grid_from_str(input: &str) -> Vec<Vec<char>> {
        let mut ret_val = Vec::with_capacity(input.lines().count());
        for line in input.lines() {
            ret_val.push(
                line.as_bytes()
                    .to_owned()
                    .iter()
                    .map(|&b| b as char)
                    .collect(),
            );
        }
        ret_val
    }

    // fn get_as_tile(&self) -> Tile {
    //
    // }
}
