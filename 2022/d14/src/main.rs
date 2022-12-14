use std::cmp::Ordering;

type Position = (usize, usize);

enum Direction {
    Right(usize),
    Down(usize),
}

struct Wall {
    sart: Position,
    direction: Direction,
}

impl TryFrom<(Position, Position)> for Wall {
    type Error = &str;

    fn try_from((left, right): (Position, Position)) -> Result<Self, Self::Error> {
        let delta = (left.0 - right.0, left.1 - right.0);

        match delta {
            (dl, dr) if dl == dr => Error("invalid wall of size 0"),
            (0, _) => Ok(match n > m { true => , false => }),
            (_, 0) => Ok(),
            _ => Error("invalid diagonal wall"),
        }
    }
}

fn parse_walls(line: &str) -> Vec<Wall> {
    let wall_positions: Vec<Position> = line.split(" -> ")
        .map(|pos| pos.split_once(',').unwrap())
        .map(|(col, row)| (col.parse::<usize>(), row.parse::<usize>()))
        .collect();

    wall_positions.windows(2).map()
}

fn part_one(file: &str) -> usize {
    let walls: Vec<Wall> = file.lines().map(parse_walls).flatten().collect();

    0
}

fn part_two(file: &str) -> usize {
    0
}

fn main() {
    let input = include_str!("../resources/input");

    println!("Part one answer: {:?}", part_one(&input));
    println!("Part two answer: {:?}", part_two(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let input = include_str!("../resources/example");
        assert_eq!(part_one(input), 24);
    }

    #[test]
    fn test_part_two() {
        let input = include_str!("../resources/example");
        assert_eq!(part_two(input), 0);
    }
}
