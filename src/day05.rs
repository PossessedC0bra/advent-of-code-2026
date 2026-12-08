use std::{collections::HashSet, num::ParseIntError, str::FromStr, vec};

enum MicrowaveAction {
    Number(u8),
    MultiplyBy(u8),
    DivideBy(u8),
    Replace(u8, u8),
    ToOctal,
    Backspace,
}

struct MicrowaveActionParseError;
impl From<ParseIntError> for MicrowaveActionParseError {
    fn from(value: ParseIntError) -> Self {
        Self
    }
}

impl FromStr for MicrowaveAction {
    type Err = MicrowaveActionParseError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        if let Some(inner) = s.strip_prefix('[').and_then(|s| s.strip_suffix(']')) {
            match inner {
                "oct" => Ok(Self::ToOctal),
                "bksp" => Ok(Self::Backspace),
                x => {
                    if let Some(num) = x.strip_prefix("*") {
                        Ok(Self::MultiplyBy(num.parse()?))
                    } else if let Some(num) = x.strip_prefix("/") {
                        Ok(Self::DivideBy(num.parse()?))
                    } else if let Some((a, b)) = x.split_once("->") {
                        Ok(Self::Replace(a.parse()?, b.parse()?))
                    } else {
                        Ok(Self::Number(x.parse()?))
                    }
                }
            }
        } else {
            Err(MicrowaveActionParseError)
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct FancyMicrowave {
    number: u32,
}

impl FancyMicrowave {
    fn new() -> Self {
        Self { number: 0 }
    }

    fn value(&self) -> u32 {
        self.number
    }

    fn append_number(&self, number: u8) -> Self {
        Self {
            number: if self.number == 0 {
                number.into()
            } else {
                self.number * 10 + u32::from(number)
            },
        }
    }

    fn multiply(&self, multipier: u8) -> Self {
        Self {
            number: self.number * (u32::from(multipier)),
        }
    }

    fn divide(&self, divisor: u8) -> Self {
        Self {
            number: self.number / (u32::from(divisor)),
        }
    }

    fn replace(&self, a: u8, with: u8) -> Self {
        Self {
            number: self
                .number
                .to_string()
                .chars()
                .map(|c| c.to_digit(10).unwrap())
                .map(|d| if d == (a.into()) { with.into() } else { d })
                .fold(0, |acc, d| acc * 10 + d),
        }
    }

    fn to_octal(&self) -> Self {
        Self {
            number: format!("{:o}", self.number).parse().unwrap(),
        }
    }

    fn backspace(&self) -> Self {
        Self {
            number: (self.number / 10),
        }
    }
}

fn parse_input(input: &str) -> Vec<MicrowaveAction> {
    input
        .split(' ')
        .map(MicrowaveAction::from_str)
        .flatten()
        .collect()
}

fn part_1(input: &str) -> u32 {
    let actions = parse_input(input);

    // algorithm:
    // start with Microwave::new() and store it in the working set and as a result
    // apply every action once to Microwave::new()
    // store the X new Microwaves as the current working set and into the results
    // apply every action once to the working set
    //

    let mut solutions = HashSet::new();
    let mut working_set: Vec<FancyMicrowave> = vec![FancyMicrowave::new()];
    (0..3).into_iter().for_each(|_| {
        working_set = working_set
            .iter()
            .flat_map(|microwave| {
                actions.iter().map(|action| match action {
                    MicrowaveAction::Number(n) => microwave.append_number(*n),
                    MicrowaveAction::MultiplyBy(m) => microwave.multiply(*m),
                    MicrowaveAction::DivideBy(d) => microwave.divide(*d),
                    MicrowaveAction::Replace(a, b) => microwave.replace(*a, *b),
                    MicrowaveAction::ToOctal => microwave.to_octal(),
                    MicrowaveAction::Backspace => microwave.backspace(),
                })
            })
            .filter(|new_microwave| solutions.insert(new_microwave.clone()))
            .collect();
    });

    solutions.iter().map(|microwave| microwave.value()).sum()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::assert_eq;

    const TEST_INPUT: &str = "[9] [*9] [/2] [1->9] [oct] [bksp]";

    #[test]
    fn test_example_part_1() {
        assert_eq!(part_1(TEST_INPUT), 4268);
    }
}
