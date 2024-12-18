use std::cmp::Ordering;
use std::collections::BinaryHeap;
use std::collections::HashSet;

type Vec2 = (isize, isize);
type Set = HashSet<Vec2>;

const DIRECTIONS: [Vec2; 4] = [(0, 1), (1, 0), (0, -1), (-1, 0)];

#[derive(Eq, PartialEq, Clone, Debug)]
struct Historian {
    position: Vec2,
    breadcrumbs: Vec<Vec2>,
}

impl Ord for Historian {
    fn cmp(&self, other: &Self) -> Ordering {
        other.cost().cmp(&self.cost())
    }
}

impl PartialOrd for Historian {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Historian {
    pub fn neighbours(&self, bytes: &Set, bounds: Vec2) -> Vec<Self> {
        DIRECTIONS
            .into_iter()
            .map(|direction| add(self.position, direction))
            .filter(|(x, y)| *x >= 0 && *y >= 0 && *x <= bounds.0 && *y <= bounds.1)
            .filter(|position| !bytes.contains(position))
            .map(|position| self.move_to(position))
            .collect()
    }

    pub fn key(&self) -> Vec2 {
        self.position
    }

    pub fn cost(&self) -> usize {
        self.breadcrumbs.len()
    }

    fn move_to(&self, position: Vec2) -> Self {
        let mut next = self.clone();

        next.position = position;
        next.breadcrumbs.push(position);

        next
    }
}

fn add(left: Vec2, right: Vec2) -> Vec2 {
    (left.0 + right.0, left.1 + right.1)
}

fn parse_bytes(puzzle: &str) -> Vec<Vec2> {
    puzzle
        .lines()
        .map(|line| line.split_once(',').unwrap())
        .map(|(x, y)| (x.parse().unwrap(), y.parse().unwrap()))
        .collect()
}

fn cheapest_path(bytes: &Set, start: Vec2, end: Vec2) -> Option<Historian> {
    let mut queue = BinaryHeap::new();
    let mut visited = HashSet::new();

    queue.push(Historian {
        position: start,
        breadcrumbs: vec![],
    });

    while let Some(historian) = queue.pop() {
        visited.insert(historian.key());

        if historian.position == end {
            return Some(historian);
        }

        for neighbour in historian.neighbours(bytes, end) {
            if !visited.contains(&neighbour.key())
                && !queue.iter().any(|queued| {
                    queued.position == neighbour.position && queued.cost() <= neighbour.cost()
                })
            {
                queue.push(neighbour);
            }
        }
    }

    None
}

fn part_one(file: &str, steps: usize, goal: Vec2) -> usize {
    let bytes = parse_bytes(file);

    let byte_set: Set = bytes.into_iter().take(steps).collect();
    let historian = cheapest_path(&byte_set, (0, 0), goal).expect("historian stuck");

    historian.cost()
}

fn part_two(file: &str, bounds: Vec2) -> String {
    let bytes = parse_bytes(file);

    let mut index = 0;
    let mut byte_set: Set = HashSet::new();

    while let Some(_historian) = cheapest_path(&byte_set, (0, 0), bounds) {
        index += 1;
        byte_set = bytes.clone().into_iter().take(index).collect();
    }

    let result = bytes[index - 1];

    format!("{},{}", result.0, result.1)
}

fn main() {
    let input = include_str!("../resources/input");

    println!("Part one answer: {}", part_one(input, 1024, (70, 70)));
    println!("Part two answer: {}", part_two(input, (70, 70)));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        assert_eq!(
            part_one(include_str!("../resources/example"), 12, (6, 6)),
            22
        );
    }

    #[test]
    fn test_part_two() {
        assert_eq!(
            part_two(include_str!("../resources/example"), (6, 6)),
            "6,1".to_string()
        );
    }
}
