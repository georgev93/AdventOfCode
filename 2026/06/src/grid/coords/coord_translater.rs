use super::{Coord, CoordTriplet};

#[derive(Debug, Default)]
pub struct CoordTranslator {
    x_delta_in: isize,
    y_delta_in: isize,
    x_delta_out: isize,
    y_delta_out: isize,
    rotation: f64,
    flip: bool,
}

impl CoordTranslator {
    pub fn new(input: &CoordTriplet, output: &CoordTriplet) -> Self {
        let needs_to_be_flipped = input.is_cw() != output.is_cw();
        let x_delta_in = input.x_delta;
        let y_delta_in = input.y_delta;
        let x_delta_out = output.x_delta;
        let y_delta_out = output.y_delta;
        let rotation = output.angles[0] - input.angles[0];
        Self {
            x_delta_in,
            y_delta_in,
            x_delta_out,
            y_delta_out,
            rotation,
            flip: needs_to_be_flipped,
        }
    }

    pub fn convert_coord_forward(&self, coord: &Coord) -> Coord {
        let mut coord = coord.to_owned();
        coord.x -= self.x_delta_in;
        coord.y -= self.y_delta_in;
        if self.flip {
            // TODO
        }
        rotate(&mut coord, self.rotation);
        coord.x += self.x_delta_out;
        coord.y += self.y_delta_out;
        coord
    }
}

fn rotate(coord: &mut Coord, rotation: f64) {
    let new_x =
        coord.x as f64 * rotation.to_radians().cos() - coord.y as f64 * rotation.to_radians().sin();
    let new_y =
        coord.x as f64 * rotation.to_radians().sin() + coord.y as f64 * rotation.to_radians().cos();

    coord.x = new_x.round() as isize;
    coord.y = new_y.round() as isize;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rotation() {
        let mut rotated: Coord = (5, 5).into();
        rotate(&mut rotated, 45.0);
        assert_eq!(Coord::from((0, 7)), rotated);
        rotate(&mut rotated, -90.0);
        assert_eq!(Coord::from((7, 0)), rotated);
    }

    #[test]
    fn translation() {
        let input_trip = CoordTriplet::new(&[(-16, -7).into(), (13, 11).into(), (-11, -16).into()]);
        let output_trip = CoordTriplet::new(&[(47, 30).into(), (29, 59).into(), (56, 35).into()]);
        let translator = CoordTranslator::new(&input_trip, &output_trip);
        assert_eq!(
            translator.convert_coord_forward(&(-16, -7).into()),
            (47, 30).into()
        );
        assert_eq!(
            translator.convert_coord_forward(&(13, 11).into()),
            (29, 59).into()
        );
        assert_eq!(
            translator.convert_coord_forward(&(-11, -16).into()),
            (56, 35).into()
        );
        // dbg!(input_trip);
        // dbg!(output_trip);
        // dbg!(translator);
        // panic!("aaahhh");
    }
}
