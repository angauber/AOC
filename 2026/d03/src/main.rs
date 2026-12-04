use itertools::Itertools;
use std::collections::HashSet;

type Position = (isize, isize);
type Square = [Position; 4];

fn trees(file: &str) -> HashSet<Position> {
    file.lines()
        .enumerate()
        .flat_map(|(row, line)| {
            line.char_indices()
                .map(move |(col, character)| match character {
                    '#' => Some((row as isize, col as isize)),
                    _ => None,
                })
        })
        .flatten()
        .collect()
}

fn project_edge_clockwise(origin: Position, edge: (isize, isize)) -> Square {
    let corner_a = (origin.0, origin.1);
    let corner_b = (corner_a.0 + edge.0, corner_a.1 + edge.1);
    let corner_c = (corner_b.0 - edge.1, corner_b.1 + edge.0);
    let corner_d = (corner_a.0 - edge.1, corner_a.1 + edge.0);

    [corner_a, corner_b, corner_c, corner_d]
}

fn project_edge_counter_clockwise(origin: Position, edge: (isize, isize)) -> Square {
    let corner_a = (origin.0, origin.1);
    let corner_b = (corner_a.0 + edge.0, corner_a.1 + edge.1);
    let corner_c = (corner_b.0 + edge.1, corner_b.1 - edge.0);
    let corner_d = (corner_a.0 + edge.1, corner_a.1 - edge.0);

    [corner_a, corner_b, corner_c, corner_d]
}

fn forest_squares_from(
    forest: &HashSet<Position>,
    origin: Position,
    include_angled: bool,
) -> Vec<Square> {
    let mut squares = vec![];

    let adjacent_corners = forest.iter().filter(|corner| **corner != origin);

    for adjacent_corner in adjacent_corners {
        let edge = (adjacent_corner.0 - origin.0, adjacent_corner.1 - origin.1);

        let angled = edge.0 != 0 && edge.1 != 0;

        if angled && !include_angled {
            continue;
        }

        let projected_squares = [
            project_edge_clockwise(origin, edge),
            project_edge_counter_clockwise(origin, edge),
        ];

        for square in projected_squares {
            if square.iter().all(|corner| forest.contains(corner)) {
                squares.push(square);
            }
        }
    }

    squares
}

fn forest_squares(file: &str, include_angled: bool) -> usize {
    let forest = trees(file);
    let forest_size = file.lines().count() as isize;

    let grid_positions = (0..forest_size).cartesian_product(0..forest_size);

    grid_positions
        .map(|position| match forest.contains(&position) {
            true => forest_squares_from(&forest, position, include_angled).len(),
            false => 0,
        })
        .sum::<usize>()
        / 8
}

fn part_one(file: &str) -> usize {
    forest_squares(file, false)
}

fn part_two(file: &str) -> usize {
    forest_squares(file, true)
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
