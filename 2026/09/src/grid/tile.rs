use crate::direction::Direction;

pub fn dirs_from_char(c: char) -> Vec<Direction> {
    use Direction::*;

    match c {
        'L' => vec![North, East],
        '|' => vec![North, South],
        'J' => vec![North, West],
        'F' => vec![East, South],
        '-' => vec![East, West],
        '7' => vec![South, West],
        '#' => vec![],
        '.' => vec![North, East, South, West],
        _ => panic!("Weird char found"),
    }
}

pub fn char_from_dirs(d1: &Direction, d2: &Direction) -> char {
    use Direction::*;

    debug_assert_ne!(d1, d2);

    let first_dir = d1.min(d2);
    let second_dir = d1.max(d2);
    match (first_dir, second_dir) {
        (North, East) => 'L',
        (North, South) => '|',
        (North, West) => 'J',
        (East, South) => 'F',
        (East, West) => '-',
        (South, West) => '7',
        (_, _) => panic!("If sorting worked, we couldn't get here"),
    }
}

pub fn other_dir_from_char(c: char, dir: &Direction) -> Direction {
    let dirs = dirs_from_char(c);
    debug_assert_eq!(dirs.len(), 2);
    if &dirs[0] == dir {
        dirs[1].to_owned()
    } else {
        dirs[0].to_owned()
    }
}

pub fn is_valid_direction_for_char(dir: &Direction, c: char) -> bool {
    let valid_dirs_for_char = dirs_from_char(c);
    valid_dirs_for_char.contains(dir)
}
