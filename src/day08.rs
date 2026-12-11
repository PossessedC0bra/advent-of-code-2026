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

fn part_2(input: &str) -> String {
    let mut word_pass = WordPass::parse(input);
    word_pass.password_start += 100_000_000_000_000;

    // Algorithm:
    // iterate through word_pass.password_start - 1 .. word_pass.password_start - 1 + word_pass.password_length
    // calculate source idx until idx 0 >= idx < seed.len()
    // solution[pw_idx] = seed[idx]

    ((word_pass.password_start - 1)..(word_pass.password_start - 1 + word_pass.password_length))
        .map(|idx| {
            let mut source_idx = idx;
            while source_idx >= word_pass.seed.len() {
                // word lenght = seed.len() + (step * (step - 1)) / 2
                // => step^2 + step - 2 (word.len() - seed.len()) = 0
                // for word.len() we use the current source index to get the number of steps that had to be taken
                let a = 1;
                let b = 1;
                let c: i64 = -2 * (source_idx - word_pass.seed.len()) as i64;
                let k = (-b + ((b * b) - (4 * a * c)).isqrt()) / (2);
                // shift k up by one due to flooring division
                let step: usize = (k + 1) as usize;
                // for every position of a word extension step its original position is the following:
                // j is the index within the extension range word[k-1..2k-1] starting from the END
                // i.E. j0 = 2k-2, j1 = 2k-3, ...
                // => source_index = (2k - 2) - j

                let j = source_idx - (word_pass.seed.len() + (step * (step - 1)) / 2);

                source_idx = 2 * step - 2 - j;
            }

            word_pass.seed.chars().nth(source_idx).unwrap()
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use std::assert_eq;

    use super::*;

    const EXAMPLE: &str = r"Seed: abcde
Password start: 60
Password length: 8";

    #[test]
    fn test_example_part_1() {
        assert_eq!(part_1(EXAMPLE), "dceacbed")
    }

    #[test]
    fn test_example_part_2() {
        assert_eq!(part_2(EXAMPLE), "edebcaac")
    }
}
