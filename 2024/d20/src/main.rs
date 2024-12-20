use std::cmp::Ordering;
use std::collections::BinaryHeap;
use std::collections::HashMap;
use std::collections::HashSet;

type Vec2 = (isize, isize);
type Set = HashSet<Vec2>;

const DIRECTIONS: [Vec2; 4] = [(0, 1), (1, 0), (0, -1), (-1, 0)];

fn add(left: Vec2, right: Vec2) -> Vec2 {
    (left.0 + right.0, left.1 + right.1)
}

fn parse_puzzle(puzzle: &str) -> (Set, Vec2, Vec2, Vec2) {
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

    let bx = *walls.iter().map(|(x, _)| x).max().unwrap();
    let by = *walls.iter().map(|(_, y)| y).max().unwrap();

    (walls, start.unwrap(), end.unwrap(), (bx, by))
}

#[derive(Eq, PartialEq, Clone, Debug, Hash)]
struct Node {
    cost: usize,
    cheated: bool,
    breadcrumbs: Vec<Vec2>,
}

impl Ord for Node {
    fn cmp(&self, other: &Self) -> Ordering {
        other.cost.cmp(&self.cost)
    }
}

impl PartialOrd for Node {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Node {
    pub fn position(&self) -> Vec2 {
        *self.breadcrumbs.last().expect("non empty breadcrumbs")
    }

    pub fn neighbours(&self, walls: &Set) -> Vec<Node> {
        DIRECTIONS
            .into_iter()
            .map(|direction| add(self.position(), direction))
            .filter(|neighbour| !walls.contains(neighbour))
            .filter(|neighbour| !self.breadcrumbs.contains(neighbour))
            .map(|neighbour| {
                let mut breadcrumbs = self.breadcrumbs.clone();

                breadcrumbs.push(neighbour);

                return Node {
                    cost: self.cost + 1,
                    cheated: self.cheated,
                    breadcrumbs,
                };
            })
            .collect()
    }

    pub fn cheated_neighbours(&self, walls: &Set, bounds: Vec2) -> Vec<Node> {
        let mut neighbours = self.neighbours(walls);

        if self.cheated {
            return neighbours;
        }

        let cheats: Vec<Node> = DIRECTIONS
            .into_iter()
            .filter_map(|direction| {
                let neighbour = add(self.position(), direction);
                let next_neighbour = add(neighbour, direction);

                let (bx, by) = bounds;
                let (nnx, nny) = next_neighbour;

                if !walls.contains(&neighbour)
                    || walls.contains(&next_neighbour)
                    || self.breadcrumbs.contains(&next_neighbour)
                    || nnx < 0
                    || nny < 0
                    || nnx > bx
                    || nny >= by
                {
                    return None;
                }

                let mut breadcrumbs = self.breadcrumbs.clone();

                breadcrumbs.push(neighbour);
                breadcrumbs.push(next_neighbour);

                Some(Node {
                    cost: self.cost + 2,
                    cheated: true,
                    breadcrumbs,
                })
            })
            .collect();

        neighbours.extend(cheats);

        neighbours
    }

    fn distance_left(&self, from: Vec2) -> usize {
        self.breadcrumbs
            .iter()
            .rev()
            .enumerate()
            .find_map(|(distance, pos)| (*pos == from).then_some(distance))
            .expect("Position from is not on track")
    }

    fn cheaper_than_or_equal(&self, other: &Node) -> bool {
        self.position() == other.position() && self.cost <= other.cost
    }
}

fn track_path(walls: &Set, start: Vec2, end: Vec2) -> Option<Node> {
    let mut queue = BinaryHeap::new();
    let mut visited = HashSet::new();

    queue.push(Node {
        cost: 0,
        cheated: false,
        breadcrumbs: vec![start],
    });

    while let Some(node) = queue.pop() {
        visited.insert(node.position());

        if node.position() == end {
            return Some(node);
        }

        for next in node.neighbours(walls) {
            if !visited.contains(&next.position())
                && !queue
                    .iter()
                    .any(|queued_node| queued_node.cheaper_than_or_equal(&next))
            {
                queue.push(next);
            }
        }
    }

    None
}

fn cheated_paths(walls: &Set, start: Vec2, end: Vec2, bounds: Vec2, threshold: usize) -> usize {
    let mut queue = BinaryHeap::new();
    let mut visited = HashSet::new();
    let mut paths = 0;

    let track = track_path(walls, start, end).expect("no path found");

    queue.push(Node {
        cost: 0,
        cheated: false,
        breadcrumbs: vec![start],
    });

    let maximum_path_cost = track.cost - threshold;

    while let Some(node) = queue.pop() {
        visited.insert(node.position());

        for next in node.cheated_neighbours(walls, bounds) {
            if next.cheated {
                if next.cost + track.distance_left(next.position()) <= maximum_path_cost {
                    paths += 1;
                }

                continue;
            }

            if !visited.contains(&next.position()) && next.cost <= maximum_path_cost {
                queue.push(next);
            }
        }
    }

    paths
}

fn part_one(file: &str, threshold: usize) -> usize {
    let (walls, start, end, bounds) = parse_puzzle(file);

    cheated_paths(&walls, start, end, bounds, threshold)
}

fn main() {
    let input = include_str!("../resources/input");

    println!("Part one answer: {:?}", part_one(input, 100));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        assert_eq!(part_one(include_str!("../resources/example"), 20), 5);
    }
}
