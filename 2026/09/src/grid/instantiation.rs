use rustc_hash::FxHashSet;

use crate::coord::Coord;
use crate::grid::Grid;

impl<T: AsRef<str>> From<T> for Grid {
    fn from(value: T) -> Self {
        let mut burnt = FxHashSet::<Coord>::default();
        let map = value
            .as_ref()
            .trim_ascii_end()
            .lines()
            .map(|l| l.chars().collect::<Vec<char>>())
            .collect::<Vec<_>>();
        let size = map.len();
        for (y, row) in map.iter().enumerate() {
            for (x, c) in row.iter().enumerate() {
                if c == &'.' {
                    burnt.insert(Coord { x, y });
                }
            }
        }

        let mut ret_val = Self {
            map,
            size,
            burnt: burnt.clone(),
            needs_connection: FxHashSet::default(),
        };

        let mut needs_connection = FxHashSet::default();
        for coord in burnt {
            if let Some(possibilities) = ret_val.get_possibilities(coord.x, coord.y)
                && possibilities.connection_needed()
            {
                needs_connection.insert(coord);
            }
        }

        ret_val.needs_connection = needs_connection;

        ret_val
    }
}
