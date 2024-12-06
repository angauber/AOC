use std::collections::HashSet;

type Position = (isize, isize);
type Walls = HashSet<Position>;

fn sum_positions(left: Position, right: Position) -> Position {
    ((left.0 + right.0), (left.1 + right.1))
}

fn parse_puzzle(puzzle: &str) -> (Walls, Position, Position) {
    let mut guard = None;
    let mut walls: Walls = HashSet::new();
    let rows = puzzle.lines().count();
    let cols = puzzle.lines().next().unwrap().len();
    let bounds = (rows as isize, cols as isize);

    let iterable_puzzle = puzzle
        .lines()
        .enumerate()
        .flat_map(|(row, line)| line.chars().enumerate().map(move |(col, c)| (row, col, c)));

    for (row, col, c) in iterable_puzzle {
        if c == '#' {
            walls.insert((row as isize, col as isize));
        }

        if c == '^' {
            guard = Some((row as isize, col as isize));
        }
    }

    (walls, bounds, guard.expect("puzzle is expected to have a guard"))
}

fn part_one(file: &str) -> usize {
    let (walls, bounds, mut guard) = parse_puzzle(file);
    let mut guard_direction = (-1, 0);
    let mut breadcrumbs = HashSet::new();

    loop {
        if guard.0 < 0 || guard.1 < 0 || guard.0 >= bounds.0 || guard.1 >= bounds.1 {
            break;
        }
        
        let next_position = sum_positions(guard, guard_direction);

        if walls.contains(&next_position) {
            guard_direction = match guard_direction {
                (-1, 0) => (0, 1),
                (0, 1) => (1, 0),
                (1, 0) => (0, -1),
                (0, -1) => (-1, 0),
                _ => panic!("invalid direction"),
            };
            continue;
        }

        breadcrumbs.insert(guard);
        guard = next_position;
    }

    breadcrumbs.len()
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
        assert_eq!(part_one(input), 41);
    }

    #[test]
    fn test_part_two() {
        let input = include_str!("../resources/example");
        assert_eq!(part_two(input), 0);
    }
}
