pub fn min_to_fix_barcode(input: impl AsRef<str>) -> u64 {
    let input = input.as_ref();
    let input_len = input.len();
    'outer: for pattern_len in 1.max(unique_chars(input))..input_len {
        let input_chunks = input.as_bytes().chunks(pattern_len).collect::<Vec<_>>();
        let mut pattern = BCPattern::from(input_chunks[0]);
        for &chunk in input_chunks.iter().skip(1) {
            if !pattern.check_against(chunk) {
                continue 'outer;
            }
        }
        return pattern_len as u64;
    }
    input.len() as u64
}

fn unique_chars(input: impl AsRef<str>) -> usize {
    let mut r_present = false;
    let mut o_present = false;
    let mut y_present = false;
    let mut g_present = false;
    let mut b_present = false;
    let mut v_present = false;
    for c in input.as_ref().chars() {
        match c {
            'r' => r_present = true,
            'o' => o_present = true,
            'y' => y_present = true,
            'g' => g_present = true,
            'b' => b_present = true,
            'v' => v_present = true,
            _ => {}
        }
    }
    let mut output = 0;
    if r_present {
        output += 1;
    }
    if o_present {
        output += 1;
    }
    if y_present {
        output += 1;
    }
    if g_present {
        output += 1;
    }
    if b_present {
        output += 1;
    }
    if v_present {
        output += 1;
    }
    output
}

pub struct BCPattern(Vec<u8>);

impl BCPattern {
    fn check_against(&mut self, other_str: impl AsRef<[u8]>) -> bool {
        let other_chars = other_str.as_ref();
        let mut new_pattern = self.0.clone();

        for (i, &p_char) in self.0.iter().enumerate() {
            if i >= other_chars.len() {
                return true;
            }
            let other_char = other_chars[i];
            if other_char == b'?' {
                continue;
            } else if p_char == b'?' {
                new_pattern[i] = other_char;
            } else if p_char != other_char {
                return false;
            }
        }
        self.0 = new_pattern;
        true
    }
}

impl<T: AsRef<[u8]>> From<T> for BCPattern {
    fn from(value: T) -> Self {
        Self(value.as_ref().to_owned())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strs_match_tests() {
        assert!(BCPattern::from("aaa").check_against("aaa"));
        assert!(BCPattern::from("a?a").check_against("aaa"));
        assert!(BCPattern::from("aaa").check_against("?aa"));
        assert!(BCPattern::from("aaa").check_against("aa"));
        assert!(!BCPattern::from("aba").check_against("aa"));
        assert!(!BCPattern::from("aba").check_against("aaa"));

        let mut patt = BCPattern::from("a?b?");
        assert!(patt.check_against("a?bb"));
        assert_eq!(patt.0, "a?bb".as_bytes());
        assert!(!patt.check_against("aaab"));
        assert_eq!(patt.0, "a?bb".as_bytes());
    }

    #[test]
    fn line_1_pt1() {
        assert_eq!(min_to_fix_barcode("rgbrgbrgbr"), 3);
    }

    #[test]
    fn line_2_pt1() {
        assert_eq!(min_to_fix_barcode("?rv"), 2);
    }

    #[test]
    fn line_3_pt1() {
        assert_eq!(min_to_fix_barcode("o??v???y"), 5);
    }

    #[test]
    fn line_4_pt1() {
        assert_eq!(min_to_fix_barcode("??bg?v??"), 4);
    }

    #[test]
    fn line_5_pt1() {
        assert_eq!(min_to_fix_barcode("??b?????"), 1);
    }

    #[test]
    fn line_6_pt1() {
        assert_eq!(min_to_fix_barcode("???"), 1);
    }

    #[test]
    fn my_tests_1() {
        assert_eq!(min_to_fix_barcode("????ggb"), 3);
    }
}
