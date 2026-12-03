struct Grid<T> {
    width: usize,
    height: usize,
    grid: Vec<T>,
}

impl<T> Grid<T> {
    fn new(width: usize, height: usize, grid: Vec<T>) -> Result<Self, GridError> {
        if width * height != grid.len() {
            return Err(GridError::SizeMissmatch);
        }

        Ok(Self {
            width,
            height,
            grid,
        })
    }

    fn width(&self) -> usize {
        self.width
    }

    fn height(&self) -> usize {
        self.height
    }

    fn get(&self, x: usize, y: usize) -> Result<&T, GridError> {
        if x >= self.width {
            return Err(GridError::WidthOutOfBounds);
        }
        if y >= self.height {
            return Err(GridError::HeightOutOfBounds);
        }

        Ok(&self.grid[y * self.width + x])
    }
}

struct HorizontalLine {
    y: usize,
    x1: usize,
    x2: usize,
}

impl HorizontalLine {
    pub fn len(&self) -> usize {
        self.x2 - self.x1
    }
}

#[derive(Debug)]
enum GridError {
    SizeMissmatch,
    WidthOutOfBounds,
    HeightOutOfBounds,
}

#[derive(Debug, PartialEq, Eq)]
enum Field {
    Empty,
    Tree,
}

impl Field {
    fn parse(c: char) -> Self {
        match c {
            '#' => Self::Tree,
            _ => Self::Empty,
        }
    }
}

fn parse_input(input: &str) -> Grid<Field> {
    let width = input.lines().next().unwrap().len();

    let mut fields: Vec<Field> = input
        .lines()
        .flat_map(|l| l.chars().map(Field::parse))
        .collect();

    fields.shrink_to_fit();

    let height = fields.len() / width;

    Grid::new(width, height, fields).unwrap()
}

pub(crate) fn part_1(input: &str) -> i32 {
    let grid = parse_input(input);

    let mut count = 0;
    let mut open_horizontal_lines: Vec<HorizontalLine> = Vec::new();
    for y in 0..grid.height() {
        let mut horizontal_lines: Vec<HorizontalLine> = (0..grid.width())
            .flat_map(|x1| {
                let grid = &grid;
                (x1..grid.width()).map(move |x2| {
                    if *grid.get(x1, y).unwrap() == Field::Tree
                        && *grid.get(x2, y).unwrap() == Field::Tree
                    {
                        Some(HorizontalLine { y, x1, x2 })
                    } else {
                        None
                    }
                })
            })
            .flatten()
            .collect();

        let lines_to_close = open_horizontal_lines
            .extract_if(0..open_horizontal_lines.len(), |line| {
                line.len() == (y - line.y)
            });

        for starting_line in lines_to_close {
            for ending_line in &horizontal_lines {
                if starting_line.x1 == ending_line.x1 && starting_line.x2 == ending_line.x2 {
                    count += 1;
                }
            }
        }

        open_horizontal_lines.append(&mut horizontal_lines);
    }

    count
}

#[derive(Debug, PartialEq, Eq)]
struct Point {
    x: i32,
    y: i32,
}

fn parse_input_part_2(input: &str) -> Vec<Point> {
    input
        .lines()
        .enumerate()
        .flat_map(|(y, line)| {
            line.chars().enumerate().filter_map(move |(x, c)| match c {
                '#' => Some(Point {
                    x: x.try_into().unwrap(),
                    y: y.try_into().unwrap(),
                }),
                _ => None,
            })
        })
        .collect()
}

fn part_2(input: &str) -> i32 {
    let tree_positions = parse_input_part_2(input);

    // algorithm:
    // iterate over all positions in tree_positions
    // iterate over all positions from the current position
    // ignore every point where other.x <= this.x
    // create a line
    // compute the opposite line in a square
    // check, whether corners are trees
    // -> yes => count += 1
    // return count

    tree_positions
        .iter()
        .enumerate()
        .flat_map(|(idx, corner1)| {
            let next_tree_positions = &tree_positions[idx..];

            next_tree_positions.iter().filter_map(|corner2| {
                if corner2.x <= corner1.x {
                    return None;
                }

                let (dx, dy) = (corner2.x - corner1.x, corner2.y - corner1.y);
                match (
                    next_tree_positions
                        .iter()
                        .find(|p| p.x == corner1.x - dy && p.y == corner1.y + dx),
                    next_tree_positions
                        .iter()
                        .find(|p| p.x == corner2.x - dy && p.y == corner2.y + dx),
                ) {
                    (Some(_), Some(_)) => Some(1),
                    _ => None,
                }
            })
        })
        .sum()
}

#[cfg(test)]
mod tests {
    use std::assert_eq;

    use super::*;

    #[test]
    fn test_part_1_example_1() {
        let input = r#"#...#
.....
.....
.....
#...#"#;

        assert_eq!(part_1(input), 1);
    }

    #[test]
    fn test_part_1_example_2() {
        let input = r#"#..#
.##.
.##.
#..#"#;

        assert_eq!(part_1(input), 2);
    }
}
