pub mod coord_translater;

#[derive(Debug, Default, Clone, Copy)]
pub struct CoordTriplet {
    coords: [Coord; 3],
    pub x_delta: isize,
    pub y_delta: isize,
    pub angles: [f64; 2],
}

impl CoordTriplet {
    pub fn new(coords: &[Coord; 3]) -> Self {
        let mut ret = Self {
            coords: coords.to_owned(),
            x_delta: 0,
            y_delta: 0,
            angles: [0.0; 2],
        };
        ret.normalize();
        ret
    }

    fn normalize(&mut self) {
        self.x_delta = self.coords[0].x;
        self.y_delta = self.coords[0].y;
        self.coords[0].x = 0;
        self.coords[0].y = 0;
        self.coords[1].x -= self.x_delta;
        self.coords[1].y -= self.y_delta;
        self.coords[2].x -= self.x_delta;
        self.coords[2].y -= self.y_delta;
        self.angles[0] = angle(self.coords[1].x, self.coords[1].y);
        self.angles[1] = angle(self.coords[2].x, self.coords[2].y);
    }

    fn is_cw(&self) -> bool {
        let mut angle_diff = self.angles[1] - self.angles[0];
        if angle_diff > 180.0 {
            angle_diff -= 360.0;
        } else if angle_diff < -180.0 {
            angle_diff += 360.0;
        }
        !angle_diff.is_sign_positive()
    }
}

fn angle(x: isize, y: isize) -> f64 {
    let xf = x as f64;
    let yf = y as f64;
    match (x.is_positive(), y.is_positive()) {
        (true, true) => (yf / xf).atan().to_degrees(),
        (false, true) => (-xf / yf).atan().to_degrees() + 90.0,
        (false, false) => (yf / xf).atan().to_degrees() + 180.0,
        (true, false) => (-xf / yf).atan().to_degrees() + 270.0,
    }
}

#[derive(Default, Debug, Copy, Clone, PartialEq, Eq)]
pub struct Coord {
    pub x: isize,
    pub y: isize,
}

impl From<(isize, isize)> for Coord {
    fn from(value: (isize, isize)) -> Self {
        Coord {
            x: value.0,
            y: value.1,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn triplets() {
        let triplet1 = CoordTriplet::new(&[(-16, -7).into(), (13, 11).into(), (-11, -16).into()]);
        let triplet_p = CoordTriplet::new(&[(47, 30).into(), (29, 59).into(), (56, 35).into()]);

        dbg!(triplet1);
        dbg!(triplet_p);
        assert!(triplet1.is_cw());
        assert!(triplet_p.is_cw());
    }
}
