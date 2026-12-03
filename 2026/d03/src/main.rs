use itertools::Itertools;
use std::cmp::min;
use std::collections::HashSet;

type Position = (usize, usize);
type Size = usize;
type Square = (Position, Size);

fn trees(file: &str) -> HashSet<Position> {
    file.lines()
        .enumerate()
        .flat_map(|(row, line)| {
            line.char_indices()
                .map(move |(col, character)| match character {
                    '#' => Some((row, col)),
                    _ => None,
                })
        })
        .flatten()
        .collect()
}

fn forest_squares_from(
    forest: &HashSet<Position>,
    forest_size: usize,
    origin: Position,
) -> Vec<Square> {
    let mut squares = vec![];
    let max_size = min(forest_size - origin.0, forest_size - origin.1);

    for size in 1..max_size {
        let square = (origin, size);

        if forest_contains_square(forest, square) {
            squares.push(square);
        }
    }

    squares
}

fn forest_contains_square(forest: &HashSet<Position>, square: Square) -> bool {
    let (origin, size) = square;
    let top_left = origin;
    let top_right = (origin.0, origin.1 + size);
    let bottom_left = (origin.0 + size, origin.1);
    let bottom_right = (origin.0 + size, origin.1 + size);

    let corners = [top_left, top_right, bottom_left, bottom_right];

    println!("square: {:?}, corners: {:?}", square, corners);

    corners.iter().all(|corner| forest.contains(corner))
}

fn part_one(file: &str) -> usize {
    let forest_size = file.lines().count();
    let forest = trees(file);

    (0..forest_size)
        .cartesian_product(0..forest_size)
        .map(|position| match forest.contains(&position) {
            true => forest_squares_from(&forest, forest_size, position).len(),
            false => 0,
        })
        .sum()
}

fn part_two(file: &str) -> usize {
    let forest_size = file.lines().count();
    let forest = trees(file);

    (0..forest_size)
        .cartesian_product(0..forest_size)
        .map(|position| match forest.contains(&position) {
            true => forest_squares_from(&forest, forest_size, position).len(),
            false => 0,
        })
        .sum()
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
        assert_eq!(part_one(include_str!("../resources/example_one")), 5);
        assert_eq!(part_one(include_str!("../resources/example_two")), 30);
    }

    #[test]
    fn test_part_two() {
        assert_eq!(part_two(include_str!("../resources/example_three")), 6);
        assert_eq!(part_two(include_str!("../resources/example_four")), 6);
        assert_eq!(part_two(include_str!("../resources/example_five")), 5);
        assert_eq!(part_two(include_str!("../resources/example_six")), 196);
    }
}
