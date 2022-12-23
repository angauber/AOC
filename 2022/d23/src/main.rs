use std::collections::{HashMap, HashSet};

#[derive(Hash, PartialEq, Eq)]
struct Position(isize, isize);

type Scan = HashSet<Position>;

enum CardinalDirection {
    North,
    NorthEast,
    East,
    SouthEast,
    South,
    SouthWest,
    West,
    NorthWest,
}

fn parse_scan(file: &str) -> Scan {
    file
        .lines()
        .enumerate()
        .flat_map(|(row_index, row)|
            row
            .chars()
            .enumerate()
            .filter_map(move |(col_index, col)| match col {
                '#' => Some(Position(row_index.try_into().unwrap(), col_index.try_into().unwrap())),
                _ => None,
            })
        )
        .collect()
}

fn part_one(file: &str) -> usize {
    let scan = parse_scan(file);


    0
}

fn part_two(file: &str) -> usize {
    0
}

fn main() {
    let input = include_str!("../resources/input");

    println!("Part one answer: {:?}", part_one(input));
    println!("Part two answer: {:?}", part_two(input));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let input = include_str!("../resources/example");
        assert_eq!(part_one(input), 0);
    }

    #[test]
    fn test_part_two() {
        let input = include_str!("../resources/example");
        assert_eq!(part_two(input), 0);
    }
}
