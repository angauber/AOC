use std::collections::{HashMap, HashSet};

type Vec2 = (isize, isize);
type Plot = HashSet<Vec2>;
type Regions = HashMap<char, Plot>;

const DIRECTIONS: [Vec2; 4] = [(0, 1), (1, 0), (0, -1), (-1, 0)];
const STAR_DIRECTIONS: [Vec2; 4] = [(-1, -1), (-1, 1), (1, -1), (1, 1)];

fn add(left: Vec2, right: Vec2) -> Vec2 {
    (left.0 + right.0, left.1 + right.1)
}

fn sub(left: Vec2, right: Vec2) -> Vec2 {
    (right.0 - left.0, right.1 - left.1)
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

fn neighbours(plot: &Plot, position: Vec2, directions: &[Vec2]) -> Vec<Vec2> {
    directions
        .iter()
        .map(|direction| add(position, *direction))
        .filter(|neighbour| plot.contains(neighbour))
        .collect()
}

fn plot_perimeter(plot: &Plot, visited: &mut Plot, position: Vec2) -> usize {
    if !plot.contains(&position) || visited.contains(&position) {
        return 0;
    };

    visited.insert(position);

    let neighbours = neighbours(plot, position, &DIRECTIONS);

    let perimeter = DIRECTIONS.len() - neighbours.len();

    neighbours
        .into_iter()
        .map(|neighbour| plot_perimeter(plot, visited, neighbour))
        .fold(perimeter, |acc, neighbour| acc + neighbour)
}

fn plot_cost(plot: &Plot) -> usize {
    let mut total = 0;
    let mut visited = HashSet::new();

    while visited.len() != plot.len() {
        let position = plot
            .iter()
            .find(|position| !visited.contains(*position))
            .expect("Expected non empty plot");

        let mut visiting = HashSet::new();
        let perimeter = plot_perimeter(plot, &mut visiting, *position);
        let area = visiting.len();

        total += area * perimeter;
        visited.extend(visiting);
    }

    total
}

fn edge_corner(plot: &Plot, plant: Vec2, default: usize, first: Vec2, second: Vec2) -> usize {
    if first.0 == second.0 || first.1 == second.1 {
        return 0;
    }

    let first_direction = sub(plant, first);
    let second_direction = sub(plant, second);

    let inner = add(plant, add(first_direction, second_direction));

    match plot.contains(&inner) {
        true => default,
        false => default + 1,
    }
}

fn corners(plot: &Plot, plant: Vec2) -> usize {
    let direct_neighbours = neighbours(plot, plant, &DIRECTIONS);

    if direct_neighbours.is_empty() {
        return 4;
    }

    if direct_neighbours.len() == 1 {
        return 2;
    }

    if direct_neighbours.len() == 2 {
        return edge_corner(plot, plant, 1, direct_neighbours[0], direct_neighbours[1]);
    }

    if direct_neighbours.len() == 3 {
        return edge_corner(plot, plant, 0, direct_neighbours[0], direct_neighbours[1])
            + edge_corner(plot, plant, 0, direct_neighbours[1], direct_neighbours[2])
            + edge_corner(plot, plant, 0, direct_neighbours[0], direct_neighbours[2]);
    }

    direct_neighbours.len() - neighbours(plot, plant, &STAR_DIRECTIONS).len()
}

fn plot_sides(plot: &Plot, visited: &mut Plot, position: Vec2) -> usize {
    if !plot.contains(&position) || visited.contains(&position) {
        return 0;
    };

    visited.insert(position);

    let sides = corners(plot, position);

    neighbours(plot, position, &DIRECTIONS)
        .into_iter()
        .map(|neighbour| plot_sides(plot, visited, neighbour))
        .fold(sides, |acc, neighbour| acc + neighbour)
}

fn plot_bulk_cost(plot: &Plot) -> usize {
    let mut total = 0;
    let mut visited = HashSet::new();

    while visited.len() != plot.len() {
        let position = plot
            .iter()
            .find(|position| !visited.contains(*position))
            .expect("Expected non empty plot");

        let mut visiting = HashSet::new();
        let sides = plot_sides(plot, &mut visiting, *position);
        let area = visiting.len();

        total += area * sides;
        visited.extend(visiting);
    }

    total
}

fn part_one(file: &str) -> usize {
    parse_regions(file).values().map(plot_cost).sum()
}

fn part_two(file: &str) -> usize {
    parse_regions(file).values().map(plot_bulk_cost).sum()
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
        assert_eq!(part_two(include_str!("../resources/example")), 80);
        assert_eq!(part_two(include_str!("../resources/example_E_bulk")), 236);
        assert_eq!(part_two(include_str!("../resources/example_large")), 1206);
    }
}
