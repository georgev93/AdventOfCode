use std::{
    fmt::Display,
    ops::{Div, Mul, Sub, SubAssign},
};

use crate::coord::Coord;

#[derive(Default, Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct FloatCoord {
    pub x: f64,
    pub y: f64,
}

impl Display for FloatCoord {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "( {}, {} )", self.x, self.y)
    }
}

impl From<Coord> for FloatCoord {
    fn from(value: Coord) -> Self {
        Self {
            x: value.x as f64,
            y: value.y as f64,
        }
    }
}

impl From<FloatCoord> for Coord {
    fn from(value: FloatCoord) -> Self {
        Self {
            x: value.x.round() as i64,
            y: value.y.round() as i64,
        }
    }
}

impl Mul<f64> for FloatCoord {
    type Output = FloatCoord;
    fn mul(self, rhs: f64) -> Self::Output {
        FloatCoord {
            x: self.x * rhs,
            y: self.y * rhs,
        }
    }
}

impl Div<f64> for FloatCoord {
    type Output = FloatCoord;
    fn div(self, rhs: f64) -> Self::Output {
        Self {
            x: self.x / rhs,
            y: self.y / rhs,
        }
    }
}

impl Sub for FloatCoord {
    type Output = FloatCoord;
    fn sub(self, rhs: Self) -> Self::Output {
        Self {
            x: self.x - rhs.x,
            y: self.y - rhs.y,
        }
    }
}

impl SubAssign for FloatCoord {
    fn sub_assign(&mut self, rhs: Self) {
        self.x -= rhs.x;
        self.y -= rhs.y;
    }
}
