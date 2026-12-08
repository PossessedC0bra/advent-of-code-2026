use std::{
    collections::HashMap,
    format,
    ops::{Add, Div},
};

struct Location<'a> {
    name: &'a str,
    position: LocationPosition<'a>,
}

enum LocationPosition<'a> {
    Absolute(Point),
    Relative { from: &'a str, offset: Point },
    Between(&'a str, &'a str),
}

#[derive(Debug, Clone)]
struct Point {
    x: i32,
    y: i32,
}

impl Add for Point {
    type Output = Self;

    fn add(self, rhs: Self) -> Self::Output {
        Self::Output {
            x: self.x + rhs.x,
            y: self.y + rhs.y,
        }
    }
}

impl Div<i32> for Point {
    type Output = Self;

    fn div(self, rhs: i32) -> Self::Output {
        Self::Output {
            x: self.x / rhs,
            y: self.y / rhs,
        }
    }
}

fn parse_input(input: &str) -> HashMap<&str, Location> {
    input
        .lines()
        .map(|line| {
            let words: Vec<&str> = line.split(" ").collect();
            let name = words[0];
            let position = match words[2] {
                "at" => {
                    let (x, y) = words[3].split_once(",").unwrap();
                    LocationPosition::Absolute(Point {
                        x: x.parse().unwrap(),
                        y: y.parse().unwrap(),
                    })
                }
                "between" => {
                    let a = words[3];
                    let b = words[5];
                    LocationPosition::Between(a, b)
                }
                relative_position => {
                    let (x, y) = relative_position.split_once(",").unwrap();
                    let relative_to = words[4];
                    LocationPosition::Relative {
                        from: relative_to,
                        offset: Point {
                            x: x.parse().unwrap(),
                            y: y.parse().unwrap(),
                        },
                    }
                }
            };

            Location { name, position }
        })
        .map(|l| (l.name, l))
        .collect()
}

fn part_1(input: &str) -> String {
    let positions = parse_input(input);

    let shovel_position = positions.get("SHOVEL").unwrap();
    let Point { x, y } = resolve_absolute_position(shovel_position, &positions, &HashMap::new());
    format!("{x},{y}")
}

fn resolve_absolute_position(
    location: &Location,
    locations: &HashMap<&str, Location>,
    memo: &HashMap<&str, Point>,
) -> Point {
    match &location.position {
        LocationPosition::Absolute(point) => point.clone(),
        LocationPosition::Relative { from, offset } => {
            let position_from =
                resolve_absolute_position(locations.get(from).unwrap(), locations, memo);
            position_from + offset.clone()
        }
        LocationPosition::Between(a, b) => {
            let position_a = resolve_absolute_position(locations.get(a).unwrap(), locations, memo);
            let position_b = resolve_absolute_position(locations.get(b).unwrap(), locations, memo);

            (position_a + position_b) / 2
        }
    }
}

#[cfg(test)]
mod tests {
    use std::assert_eq;

    use super::*;

    const EXAMPLE_INPUT: &str = r#"A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B"#;

    #[test]
    fn part_1_test_example() {
        assert_eq!(part_1(EXAMPLE_INPUT), "10185,13797")
    }
}
