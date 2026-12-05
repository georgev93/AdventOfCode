use std::fmt::Debug;

#[derive(Clone, PartialEq, Eq)]
pub enum Button {
    Num(u64),
    Mult(u64),
    Div(u64),
    Replace(u64, u64),
    Oct,
    Bksp,
    None,
}

impl Debug for Button {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Button::Num(n) => f.write_fmt(format_args!("Num({n})")),
            Button::Mult(n) => f.write_fmt(format_args!("Mult({n})")),
            Button::Div(n) => f.write_fmt(format_args!("Div({n})")),
            Button::Bksp => f.write_str("Bksp"),
            Button::Replace(a, b) => f.write_fmt(format_args!("Repl({a}, {b})")),
            Button::Oct => f.write_str("Oct"),
            Button::None => f.write_str("None"),
        }
    }
}

impl<T: AsRef<[u8]>> From<T> for Button {
    fn from(value: T) -> Self {
        let value = value.as_ref().split(|&b| b == b']').next().unwrap();
        match value[0] {
            b'o' => Button::Oct,
            b'b' => Button::Bksp,
            n @ b'0'..=b'9' => {
                if value.len() == 1 {
                    Button::Num(byte_to_num(n))
                } else {
                    Button::Replace(byte_to_num(n), byte_to_num(value[3]))
                }
            }
            b'*' => Button::Mult(byte_to_num(value[1])),
            b'/' => Button::Div(byte_to_num(value[1])),
            _ => panic!("aaaahhh"),
        }
    }
}

impl Button {
    pub fn press_on(&self, input_state: u64) -> u64 {
        match self {
            Button::None => input_state,
            Button::Num(n) => input_state * 10 + n,
            Button::Mult(n) => input_state * n,
            Button::Div(n) => input_state / n,
            Button::Bksp => input_state / 10,
            Button::Replace(input, output) => {
                if *input == 0 && input_state == 0 {
                    return *output;
                }
                let mut out = 0;
                let mut place_mult = 1;
                while let state_place = (input_state / place_mult)
                    && state_place > 0
                {
                    let state_place = state_place % 10;
                    if state_place == *input {
                        out += place_mult * output;
                    } else {
                        out += place_mult * state_place;
                    }
                    place_mult *= 10;
                }
                out
            }
            Button::Oct => {
                let mut out = 0;
                let mut digit = 0;
                while let state_place = (input_state / 8u64.pow(digit))
                    && state_place > 0
                {
                    let state_place = state_place % 8;
                    out += 10u64.pow(digit) * state_place;
                    digit += 1;
                }
                out
            }
        }
    }

    pub fn can_be_first(&self) -> bool {
        match self {
            Button::Num(_) => true,
            Button::Mult(_) => false,
            Button::Div(_) => false,
            Button::Bksp => false,
            Button::Replace(_, _) => true,
            Button::Oct => false,
            Button::None => false,
        }
    }
}

#[inline(always)]
fn byte_to_num(input: u8) -> u64 {
    (input - b'0') as u64
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn button_instantiation() {
        assert_eq!(Button::Num(9), "9".into());
        assert_eq!(Button::Num(0), "0".into());
        assert_eq!(Button::Mult(3), "*3".into());
        assert_eq!(Button::Div(4), "/4".into());
        assert_eq!(Button::Replace(0, 8), "0->8".into());
        assert_eq!(Button::Oct, "oct".into());
        assert_eq!(Button::Bksp, "bksp".into());
    }

    #[test]
    fn num_button_press() {
        assert_eq!(Button::Num(9).press_on(0), 9);
        assert_eq!(Button::Num(9).press_on(100), 1009);
        assert_eq!(Button::Num(3).press_on(3), 33);
    }

    #[test]
    fn mult_button_press() {
        assert_eq!(Button::Mult(9).press_on(0), 0);
        assert_eq!(Button::Mult(9).press_on(9), 81);
        assert_eq!(Button::Mult(3).press_on(100), 300);
    }

    #[test]
    fn div_button_press() {
        assert_eq!(Button::Div(2).press_on(40), 20);
        assert_eq!(Button::Div(4).press_on(0), 0);
    }

    #[test]
    fn replace_button_press() {
        assert_eq!(Button::Replace(2, 4).press_on(402), 404);
        assert_eq!(Button::Replace(2, 4).press_on(0), 0);
        assert_eq!(Button::Replace(1, 8).press_on(101), 808);
        assert_eq!(Button::Replace(2, 3).press_on(1234), 1334);
        assert_eq!(Button::Replace(0, 9).press_on(0), 9);
    }

    #[test]
    fn backspace_button_press() {
        assert_eq!(Button::Bksp.press_on(402), 40);
        assert_eq!(Button::Bksp.press_on(40), 4);
        assert_eq!(Button::Bksp.press_on(4), 0);
        assert_eq!(Button::Bksp.press_on(0), 0);
    }

    #[test]
    fn octal_button_press() {
        assert_eq!(Button::Oct.press_on(123), 173);
        assert_eq!(Button::Oct.press_on(173), 255);
    }
}
