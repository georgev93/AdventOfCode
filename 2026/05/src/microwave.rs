mod button;

use std::collections::BTreeSet;

use button::Button;

#[derive(Debug)]
pub struct Microwave {
    buttons: Vec<Button>,
    possible_3_press_combos: Vec<Vec<Button>>,
    possible_4_press_combos: Vec<Vec<Button>>,
    possible_3_nums: Vec<u64>,
    possible_4_nums: Vec<u64>,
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

        let mut possible_3_press_combos = first_button_press;
        possible_3_press_combos.extend(second_button_press);
        possible_3_press_combos.extend(third_button_press.clone());

        let mut possible_4_press_combos = possible_3_press_combos.clone();
        let fourth_button_press = extend(&third_button_press, &buttons);
        possible_4_press_combos.extend(fourth_button_press);

        Self {
            buttons,
            possible_3_press_combos,
            possible_4_press_combos,
            possible_3_nums: Vec::new(),
            possible_4_nums: Vec::new(),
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

    pub fn press_all_3_possibilities(&mut self) {
        for combo in &self.possible_3_press_combos {
            let mut num = 0;
            for button in combo {
                num = button.press_on(num);
            }
            self.possible_3_nums.push(num);
        }
    }

    pub fn press_all_4_possibilities(&mut self) {
        let mut hashset: BTreeSet<u64> = self.possible_3_nums.iter().cloned().collect();
        loop {
            let new_nums = new_nums(&hashset, &self.buttons);
            if new_nums.is_empty() {
                break;
            }
            hashset.extend(new_nums);
        }
        dbg!(&hashset);
        self.possible_4_nums = hashset.into_iter().collect();
    }

    pub fn get_3_sum(&mut self) -> u64 {
        self.possible_3_nums.sort();
        self.possible_3_nums.dedup();
        self.possible_3_nums.iter().sum()
    }

    pub fn get_4_sum(&mut self) -> u64 {
        self.possible_4_nums.iter().sum()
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

fn new_nums(set: &BTreeSet<u64>, buttons: &[Button]) -> Vec<u64> {
    let mut out = Vec::with_capacity(10000);
    for num in set {
        for button in buttons {
            let butt_result = button.press_on(*num);
            if butt_result < 10000 && !set.contains(&butt_result) {
                out.push(butt_result);
            }
        }
    }
    out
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
        mic.press_all_3_possibilities();
        assert_eq!(mic.get_3_sum(), 4268);
    }
}
