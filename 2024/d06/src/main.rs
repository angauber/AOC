use std::collections::HashSet;

type Vec2 = (isize, isize);
type Walls = HashSet<Vec2>;
type BreadCrumbs = HashSet<Vec2>;

fn sum_positions(left: Vec2, right: Vec2) -> Vec2 {
    ((left.0 + right.0), (left.1 + right.1))
}

fn parse_puzzle(puzzle: &str) -> (Walls, Vec2, Vec2) {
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

    (
        walls,
        bounds,
        guard.expect("puzzle is expected to have a guard"),
    )
}

fn traverse(
    walls: &Walls,
    bounds: Vec2,
    from: Vec2,
    obstacle: Option<Vec2>,
) -> Option<BreadCrumbs> {
    let mut breadcrumbs = HashSet::new();
    let mut direction = (-1, 0);
    let mut guard = from;

    loop {
        // The guard escaped
        if guard.0 < 0 || guard.1 < 0 || guard.0 >= bounds.0 || guard.1 >= bounds.1 {
            break;
        }

        // The guard is stuck
        if breadcrumbs.contains(&(guard, direction)) {
            return None;
        }

        let next_position = sum_positions(guard, direction);

        if walls.contains(&next_position) || Some(next_position) == obstacle {
            direction = match direction {
                (-1, 0) => (0, 1),
                (0, 1) => (1, 0),
                (1, 0) => (0, -1),
                (0, -1) => (-1, 0),
                _ => panic!("invalid direction"),
            };
            continue;
        }

        breadcrumbs.insert((guard, direction));
        guard = next_position;
    }

    Some(breadcrumbs.iter().map(|(position, _)| *position).collect())
}

fn part_one(file: &str) -> usize {
    let (walls, bounds, from) = parse_puzzle(file);

    traverse(&walls, bounds, from, None).unwrap().len()
}

fn part_two(file: &str) -> usize {
    let (walls, bounds, from) = parse_puzzle(file);

    let breadcrumbs = traverse(&walls, bounds, from, None).unwrap();

    breadcrumbs
        .iter()
        .filter(|position| **position != from)
        .filter(|position| traverse(&walls, bounds, from, Some(**position)).is_none())
        .count()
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
        assert_eq!(part_two(input), 6);
    }
}
