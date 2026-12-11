use std::str::FromStr;

enum Instruction {
    Addition { rhs: i64 },
    Subtraction { lhs: i64 },
}

impl FromStr for Instruction {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let parts: Vec<_> = s.trim().split(' ').collect();
        match parts[1] {
            "+" => Ok(Self::Addition {
                rhs: parts[2].parse().unwrap(),
            }),
            "-" => Ok(Self::Subtraction {
                lhs: parts[0].parse().unwrap(),
            }),
            _ => Err(()),
        }
    }
}

impl Instruction {
    fn evaluate(&self, acc: i64) -> i64 {
        match self {
            Instruction::Addition { rhs } => acc + rhs,
            Instruction::Subtraction { lhs } => lhs - acc,
        }
    }
}

enum Condition {
    GreaterThan { rhs: i64 },
    LowerThan { rhs: i64 },
}

impl Condition {
    fn evaluate(&self, acc: i64) -> bool {
        match self {
            Condition::GreaterThan { rhs } => acc > *rhs,
            Condition::LowerThan { rhs } => acc < *rhs,
        }
    }
}

impl FromStr for Condition {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let parts: Vec<_> = s.trim().split(' ').collect();
        match parts[1] {
            ">" => Ok(Self::GreaterThan {
                rhs: parts[2].parse().unwrap(),
            }),
            "<" => Ok(Self::LowerThan {
                rhs: parts[2].parse().unwrap(),
            }),
            _ => Err(()),
        }
    }
}

fn parse_input(input: &str) -> Vec<(Instruction, Option<Condition>)> {
    input
        .lines()
        .map(|line| {
            let rhs = line.split_once('=').unwrap().1;
            if let Some((raw_operation, raw_condition)) = rhs.split_once("if") {
                (
                    raw_operation.parse().unwrap(),
                    Some(raw_condition.parse().unwrap()),
                )
            } else {
                (rhs.parse().unwrap(), None)
            }
        })
        .collect()
}

fn part_1(input: &str) -> i64 {
    let operations = parse_input(input);
    operations
        .into_iter()
        .fold(2026, |acc, (operation, condition)| {
            if condition.is_none_or(|cond| cond.evaluate(acc)) {
                operation.evaluate(acc)
            } else {
                acc
            }
        })
}

#[cfg(test)]
mod tests {
    use std::assert_eq;

    use super::*;

    const EXAMPLE: &str = r"acc = acc + 48 if acc < 460
acc = 1538 - acc
acc = 2109 - acc if acc > 1055
acc = acc + 513
acc = acc + -8 if acc > 1554
acc = 3937 - acc
acc = 4773 - acc if acc > 2385
acc = acc + 1 if acc > 2380
acc = 4765 - acc if acc < 2382
acc = acc + -1 if acc < 2384
acc = 4769 - acc if acc < 2385
acc = acc + -359";

    #[test]
    fn test_example_part_1() {
        assert_eq!(part_1(EXAMPLE), 3545)
    }

    #[test]
    fn test_personal_part_1() {
        assert_eq!(part_1(include_str!("../input/day11.txt")), 0)
    }
}
