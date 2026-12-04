pub fn min_to_fix_barcode(input: impl AsRef<str>) -> u64 {
    let input = input.as_ref();
    let input_len = input.len();
    for pattern_len in 1.max(unique_chars(input))..input_len {
        let input_chunks = input.as_bytes().chunks(pattern_len).collect::<Vec<_>>();
        let mut chunks_match = true;
        for &chunk in input_chunks.iter().skip(1) {
            chunks_match &= strs_match(chunk, input_chunks[0]);
        }
        if !chunks_match {
            continue;
        }
        let rev_input = input.as_bytes().iter().rev().copied().collect::<Vec<u8>>();
        let rev_input_chunks = rev_input.chunks(pattern_len).collect::<Vec<_>>();
        for &chunk in rev_input_chunks.iter().skip(1) {
            chunks_match &= strs_match(chunk, rev_input_chunks[0]);
        }
        if chunks_match {
            return pattern_len as u64;
        }
        // if input
        //     .as_bytes()
        //     .chunks(pattern_len)
        //     .collect::<Vec<_>>()
        //     .windows(2)
        //     .all(|w| strs_match(w[0], w[1]))
        // {
        //     return pattern_len as u64;
        // }
        // let input_as_bytes = unsafe { input.chars() };
        // let input_windows = input_as_bytes.windows(pattern_len).collect::<Vec<_>>();
        // dbg!(pattern_len);
        // dbg!(input_windows);
    }
    input.len() as u64
}

fn strs_match(a_str: impl AsRef<[u8]>, b_str: impl AsRef<[u8]>) -> bool {
    let b_chars = b_str.as_ref();
    for (i, &a) in a_str.as_ref().iter().enumerate() {
        if i >= b_chars.len() {
            return true;
        }
        let b = b_chars[i];
        if a != b'?' && b != b'?' && a != b {
            return false;
        }
    }
    true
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strs_match_tests() {
        assert!(strs_match("aaa", "aaa"));
        assert!(strs_match("a?a", "aaa"));
        assert!(strs_match("aaa", "?aa"));
        assert!(strs_match("aaa", "aa"));
        assert!(!strs_match("aba", "aa"));
        assert!(!strs_match("aba", "aaa"));
        assert!(!strs_match("aba", "?aa"));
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

    // #[test]
    // fn my_tests_1() {
    //     assert_eq!(min_to_fix_barcode("????ggb"), 3);
    // }
}
