use std::collections::HashMap;

pub(crate) fn part_1(input: &str) -> i32 {
    let counts = input
        .lines()
        .filter_map(|num| num.parse::<i32>().ok())
        .fold(HashMap::new(), |mut acc, val| {
            match acc.get_mut(&val) {
                Some(old_count) => {
                    *old_count += 1;
                }
                None => {
                    acc.insert(val, 1);
                }
            };

            acc
        });

    let mut pairs: Vec<(i32, i32)> = counts.into_iter().collect::<Vec<(i32, i32)>>();
    pairs.sort_unstable_by(|(_, count_1), (_, count_2)| count_2.cmp(count_1));
    pairs.iter().take(3).fold(1, |acc, (id, _)| acc * id)
}

pub(crate) fn part_2(input: &str) -> i32 {
    let counts = input
        .lines()
        .filter_map(|num| num.parse::<i32>().ok())
        .fold(HashMap::new(), |mut acc, val| {
            match acc.get_mut(&val) {
                Some(old_count) => {
                    *old_count += 1;
                }
                None => {
                    acc.insert(val, 1);
                }
            };

            acc
        });

    let mut pairs: Vec<(i32, i32)> = counts.into_iter().collect::<Vec<(i32, i32)>>();
    pairs.sort_unstable_by(|(_, count_1), (_, count_2)| count_1.cmp(count_2));
    pairs.iter().take(3).fold(1, |acc, (id, _)| acc * id)
}

#[cfg(test)]
mod tests {
    use super::*;

    use std::assert_eq;

    const PART_1_TEST_INPUT: &str = r#"
57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76
"#;

    #[test]
    fn test_part_1() {
        let result = part_1(PART_1_TEST_INPUT);
        assert_eq!(result, 186_276)
    }

    #[test]
    fn test_part_2() {
        assert_eq!(part_2(PART_1_TEST_INPUT), 193050)
    }
}
