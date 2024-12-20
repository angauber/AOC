use std::cmp::Ordering;
use std::collections::BinaryHeap;
use std::collections::HashSet;

type Vec2 = (isize, isize);
type Set = HashSet<Vec2>;

const DIRECTIONS: [Vec2; 4] = [(0, 1), (1, 0), (0, -1), (-1, 0)];

#[derive(Eq, PartialEq, Clone)]
struct Node {
    cost: usize,
    position: Vec2,
}

impl Ord for Node {
    fn cmp(&self, other: &Self) -> Ordering {
        other
            .cost
            .cmp(&self.cost)
    }
}

impl PartialOrd for Node {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Node { 
    pub fn key(&self) -> Vec2 {
        self.position
    }

    pub fn neighbours(&self, walls: &Set) -> Vec<Node> {
        DIRECTIONS
            .into_iter()
            .map(|direction| add(self.position, direction))
            .filter(|neighbour| !walls.contains(neighbour))
            .map(|neighbour|
                Node {
                cost: self.cost + 1,
                position: neighbour,
            })
            .collect()
    }
}

fn add(left: Vec2, right: Vec2) -> Vec2 {
    (left.0 + right.0, left.1 + right.1)
}

fn parse_puzzle(puzzle: &str) -> (Set, Vec2, Vec2) {
    let mut walls: Set = HashSet::new();
    let mut start = None;
    let mut end = None;

    let entities = puzzle.lines().enumerate().flat_map(|(row, line)| {
        line.chars()
            .enumerate()
            .map(move |(col, entity)| ((row as isize, col as isize), entity))
    });

    for (pos, entity) in entities {
        if entity == '#' {
            walls.insert(pos);
        }

        if entity == 'S' {
            start = Some(pos);
        }

        if entity == 'E' {
            end = Some(pos);
        }
    }

    (walls, start.unwrap(), end.unwrap())
}

fn cheapest_path(
    walls: &Set,
    start: Vec2,
    end: Vec2,
) -> Option<Node> {
    let mut queue = BinaryHeap::new();
    let mut visited = HashSet::new();

    queue.push(Node {
        cost: 0,
        position: start,
    });

    while let Some(node) = queue.pop() {
        visited.insert(node.key());

        if node.position == end {
            return Some(node);
        }

        for next in node.neighbours(walls) {
            if !visited.contains(&next.key()) && !queue.iter().any(|queued_node| queued_node.position == next.position && queued_node.cost <= next.cost) {
                queue.push(next);
            }
        }
    }

    None
}

fn part_one(file: &str) -> usize {
    let (walls, node, goal) = parse_puzzle(file);

    let initial_cost = cheapest_path(&walls, node, goal)
        .expect("node stuck")
        .cost;

    initial_cost
}

fn main() {
    let input = include_str!("../resources/input");

    println!("Part one answer: {:?}", part_one(input));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        assert_eq!(part_one(include_str!("../resources/example")), 84);
    }
}
