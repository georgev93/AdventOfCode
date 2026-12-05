mod button;

use button::Button;

#[derive(Debug)]
pub struct Microwave {
    buttons: Vec<Button>,
    possible_press_combos: Vec<Vec<Button>>,
    possible_nums: Vec<u64>,
}

impl<T: AsRef<str>> From<T> for Microwave {
    fn from(value: T) -> Self {
        let mut buttons = Vec::new();
        let button_strs = value.as_ref().split('[').skip(1).collect::<Vec<_>>();
        for button_str in button_strs {
            buttons.push(Button::from(button_str));
        }
        let first_button_press: Vec<Vec<Button>> = Self::possible_first_press(&buttons)
            .iter()
            .cloned()
            .map(|x| vec![x])
            .collect();
        let second_button_press = extend(&first_button_press, &buttons);
        let third_button_press = extend(&second_button_press, &buttons);

        let mut possible_press_combos = first_button_press;
        possible_press_combos.extend(second_button_press);
        possible_press_combos.extend(third_button_press);

        Self {
            buttons,
            possible_press_combos,
            possible_nums: Vec::new(),
        }
    }
}

impl Microwave {
    fn possible_first_press(buttons: &[Button]) -> Vec<Button> {
        let out: Vec<Button> = buttons.to_owned();
        out.into_iter()
            .filter(Button::can_be_first)
            .collect::<Vec<_>>()
    }

    pub fn press_all_possibilities(&mut self) {
        for combo in &self.possible_press_combos {
            let mut num = 0;
            for button in combo {
                num = button.press_on(num);
            }
            self.possible_nums.push(num);
        }
    }

    pub fn get_sum(&mut self) -> u64 {
        self.possible_nums.sort();
        self.possible_nums.dedup();
        dbg!(&self);
        self.possible_nums.iter().sum()
    }
}

fn extend(existing_combos: &[Vec<Button>], buttons: &[Button]) -> Vec<Vec<Button>> {
    existing_combos
        .iter()
        .flat_map(|combo| {
            buttons.iter().map(move |b| {
                let mut next = combo.clone();
                next.push(b.clone());
                next
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn button_instantiation() {
        let mut mic = Microwave::from("[9] [*9] [/2] [1->9] [oct] [bksp]");
        assert_eq!(mic.buttons[0], Button::Num(9));
        assert_eq!(mic.buttons[1], Button::Mult(9));
        assert_eq!(mic.buttons[2], Button::Div(2));
        assert_eq!(mic.buttons[3], Button::Replace(1, 9));
        assert_eq!(mic.buttons[4], Button::Oct);
        assert_eq!(mic.buttons[5], Button::Bksp);
        mic.press_all_possibilities();
        assert_eq!(mic.get_sum(), 4268);
    }
}
