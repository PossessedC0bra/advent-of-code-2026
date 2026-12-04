use std::{collections::HashMap, matches};

pub(crate) fn part_1(input: &str) -> usize {
    input.lines().map(cost_to_print_bar_code).sum()
}

pub(crate) fn part_2(input: &str) -> usize {
    let barcode = input.replace("\n", "");
    cost_to_print_bar_code(&barcode)
}

fn parse_barcode(input: &str) -> HashMap<char, Vec<usize>> {
    input
        .chars()
        .enumerate()
        .fold(HashMap::new(), |mut acc, (idx, c)| {
            if matches!(c, 'r' | 'o' | 'y' | 'g' | 'b' | 'v') {
                let entry = acc.entry(c).or_insert(Vec::new());
                entry.push(idx);
            }

            acc
        })
}

fn cost_to_print_bar_code(barcode: &str) -> usize {
    //   "??bg?v??"
    //   "bvbg"
    // idx formula to solve = x*p + i
    // where
    //      x = #repetitions of pattern
    //      p = pattern length
    //      i = index of character withing pattnr
    //   b -> 2 = x*p + i
    //   g -> 3 = x * p + i
    //   v -> 5 = x * p + i
    // b => 2 mod p = (x*p + i) mod p =
    let letter_positions = parse_barcode(barcode);
    if letter_positions.is_empty() {
        return 1;
    }

    // the unique letter
    let min_lenght = letter_positions.len();
    (min_lenght..=barcode.len())
        .find(|pattern_length| {
            let mut pattern: Vec<char> = vec![' '; *pattern_length];

            for (c, positions) in &letter_positions {
                for pos in positions {
                    let char_pattern_index = pos % pattern_length;
                    match pattern[char_pattern_index] {
                        ' ' => {
                            pattern[char_pattern_index] = *c;
                        }
                        x if x == *c => {}
                        _ => return false,
                    }
                }
            }

            true
        })
        .unwrap()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{assert_eq, println};

    #[test]
    fn test_part_1_example() {
        let input = r#"rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???"#;

        assert_eq!(part_1(input), 16)
    }

    #[test]
    fn test_barcode_cost_1() {
        let input = "rgbrgbrgbr";
        assert_eq!(cost_to_print_bar_code(input), 3);
    }

    #[test]
    fn test_barcode_cost_2() {
        let input = "?rv";
        assert_eq!(cost_to_print_bar_code(input), 2);
    }

    #[test]
    fn test_barcode_cost_3() {
        let input = "o??v???y";
        assert_eq!(cost_to_print_bar_code(input), 5);
    }

    #[test]
    fn test_barcode_cost_4() {
        let input = "??bg?v??";
        assert_eq!(cost_to_print_bar_code(input), 4);
    }

    #[test]
    fn test_barcode_cost_5() {
        let input = "??b?????";
        assert_eq!(part_1(input), 1);
    }

    #[test]
    fn test_barcode_cost_6() {
        let input = "???";
        assert_eq!(part_1(input), 1);
    }

    #[test]
    fn test_part_1() {
        let input = include_str!("../input/day04.txt");
        assert_eq!(part_2(input), 0);
    }
}
