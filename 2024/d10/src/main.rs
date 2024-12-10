use std::collections::{HashMap, HashSet};

type Vec2 = (isize, isize);
type Map = HashMap<Vec2, isize>;

const DIRECTIONS: [Vec2; 4] = [
    (-1, 0),
    (0, 1),
    (1, 0),
    (0, -1),
];

fn sum_positions(left: Vec2, right: Vec2) -> Vec2 {
    ((left.0 + right.0), (left.1 + right.1))
}

fn parse_puzzle(puzzle: &str) -> Map {
    let mut map = HashMap::new();

    let iterable_puzzle = puzzle
        .lines()
        .enumerate()
        .flat_map(|(row, line)| line.chars().enumerate().map(move |(col, c)| (row, col, c)));

    for (row, col, c) in iterable_puzzle {
        map.insert((row as isize, col as isize), c.to_digit(10).unwrap() as isize);
    }

    map
}

fn trail_score(map: &Map, position: Vec2, from: isize) -> HashSet<Vec2> {
    let Some(height) = map.get(&position) else {
        return HashSet::new();
    };

    if *height != from + 1 {
        return HashSet::new();
    }

    if *height == 9 {
        return HashSet::from([position]);
    }

    DIRECTIONS
        .into_iter()
        .map(|direction|trail_score(map, sum_positions(position, direction), *height))
        .fold(HashSet::new(), |mut acc, set| { acc.extend(set); acc}) 
}

fn trail_rating(map: &Map, position: Vec2, from: isize) -> usize {
    let Some(height) = map.get(&position) else {
        return 0;
    };

    if *height != from + 1 {
        return 0;
    }

    if *height == 9 {
        return 1;
    }

    DIRECTIONS
        .into_iter()
        .map(|direction|trail_rating(map, sum_positions(position, direction), *height))
        .sum()
}

fn part_one(file: &str) -> usize {
    let map = parse_puzzle(file);

    map.clone().into_iter().filter_map(|(position, height)| match height { 
        0 => Some(trail_score(&map, position, -1).len()),
        _ => None,
    }).sum()
}

fn part_two(file: &str) -> usize {
    let map = parse_puzzle(file);

    map.clone().into_iter().filter_map(|(position, height)| match height { 
        0 => Some(trail_rating(&map, position, -1)),
        _ => None,
    }).sum()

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
        assert_eq!(part_one(include_str!("../resources/basic_scoring_example")), 1);
        assert_eq!(part_one(include_str!("../resources/example")), 36);
    }

    #[test]
    fn test_part_two() {
        assert_eq!(part_two(include_str!("../resources/basic_rating_example")), 227);
        assert_eq!(part_two(include_str!("../resources/example")), 81);
    }
}
