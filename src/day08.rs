use std::str::FromStr;

struct WordPass {
    seed: String,
    password_start: usize,
    password_length: usize,
}

impl WordPass {
    fn parse(s: &str) -> Self {
        let lines: Vec<_> = s.lines().collect();

        let seed = lines[0].split_once(':').unwrap().1.trim().to_string();
        let password_start = lines[1].split_once(':').unwrap().1.trim().parse().unwrap();
        let password_length = lines[2].split_once(':').unwrap().1.trim().parse().unwrap();

        Self {
            seed,
            password_start,
            password_length,
        }
    }
}

fn part_1(input: &str) -> String {
    let word_pass = WordPass::parse(input);

    let mut word = word_pass.seed.clone();
    let mut step = 1;
    while word.len() < (word_pass.password_start + word_pass.password_length) {
        let tail: Vec<_> = word[(step - 1)..((step - 1) + step)]
            .chars()
            .rev()
            .collect();
        word.extend(tail);
        step += 1;
    }

    word[(word_pass.password_start - 1)..(word_pass.password_start - 1) + word_pass.password_length]
        .to_string()
}

#[cfg(test)]
mod tests {
    use std::assert_eq;

    use super::*;

    #[test]
    fn test_example_part_1() {
        assert_eq!(
            part_1(
                r"Seed: abcde
Password start: 60
Password length: 8"
            ),
            "dceacbed"
        )
    }

    #[test]
    fn test_personal_part_1() {
        assert_eq!(part_1(include_str!("../input/day08.txt")), "")
    }
}
