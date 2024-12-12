use std::collections::{HashMap, HashSet};

type Vec2 = (isize, isize);
type Plot = HashSet<Vec2>;
type Regions = HashMap<char, Plot>;

const DIRECTIONS: [Vec2; 4] = [(0, 1), (1, 0), (0, -1), (-1, 0)];

fn sum(left: Vec2, right: Vec2) -> Vec2 {
    ((left.0 + right.0), (left.1 + right.1))
}

fn parse_regions(puzzle: &str) -> Regions {
    let mut regions: Regions = HashMap::new();
    let plants = puzzle.lines().enumerate().flat_map(|(row, line)| {
        line.chars()
            .enumerate()
            .map(move |(col, plant)| ((row as isize, col as isize), plant))
    });

    for (position, plant) in plants {
        regions
            .entry(plant)
            .and_modify(|positions| {
                positions.insert(position);
            })
            .or_insert(HashSet::from([position]));
    }

    regions
}

fn neighbours(plot: &Plot, position: Vec2) -> Vec<Vec2> {
    DIRECTIONS
        .into_iter()
        .map(|direction| sum(position, direction))
        .filter(|neighbour| plot.contains(neighbour))
        .collect()
}

fn traverse(plot: &Plot, visited: &mut Plot, position: Vec2) -> Vec2 {
    if !plot.contains(&position) || visited.contains(&position) {
        return (0, 0);
    };

    visited.insert(position);

    let neighbours = neighbours(plot, position);

    let area = 1;
    let perimeter = DIRECTIONS.len() - neighbours.len();

    neighbours
        .into_iter()
        .map(|neighbour| traverse(plot, visited, neighbour))
        .fold((area, perimeter as isize), |acc, neighbour| {
            sum(acc, neighbour)
        })
}

fn area_cost(plot: &Plot) -> usize {
    let mut total = 0;
    let mut visited = HashSet::new();

    while visited.len() != plot.len() {
        let position = plot
            .iter()
            .find(|position| !visited.contains(*position))
            .expect("Expected non empty plot");

        let (area, perimeter) = traverse(plot, &mut visited, *position);

        total += area * perimeter;
    }

    total as usize
}

fn part_one(file: &str) -> usize {
    let regions = parse_regions(file);

    regions.values().map(area_cost).sum()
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
        assert_eq!(part_one(include_str!("../resources/example")), 140);
        assert_eq!(part_one(include_str!("../resources/example_large")), 1930);
    }

    #[test]
    fn test_part_two() {
        let input = include_str!("../resources/example");
        assert_eq!(part_two(input), 0);
    }
}
