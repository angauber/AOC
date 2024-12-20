use std::cmp::Ordering;
use std::collections::BinaryHeap;
use std::collections::HashSet;

type Vec2 = (isize, isize);
type Set = HashSet<Vec2>;

const DIRECTIONS: [Vec2; 4] = [(0, 1), (1, 0), (0, -1), (-1, 0)];

fn add(left: Vec2, right: Vec2) -> Vec2 {
    (left.0 + right.0, left.1 + right.1)
}

fn distance((xa, ya): Vec2, (xb, yb): Vec2) -> usize {
    xb.abs_diff(xa) + yb.abs_diff(ya)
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

                Node {
                    cost: self.cost + 1,
                    cheated: self.cheated,
                    breadcrumbs,
                }
            })
            .collect()
    }

    pub fn cheated_neighbours(&self, track: &[Vec2], picoseconds: usize) -> Vec<Node> {
        let max_track_distance = match self.cheated {
            true => 1,
            false => picoseconds,
        };

        track
            .iter()
            .filter_map(|cheat| {
                let dist = distance(self.position(), *cheat);

                if dist == 0 || dist > max_track_distance {
                    return None;
                }

                if self.breadcrumbs.contains(cheat) {
                    return None;
                }

                let mut breadcrumbs = self.breadcrumbs.clone();

                breadcrumbs.push(*cheat);

                Some(Node {
                    cost: self.cost + dist,
                    cheated: dist > 1,
                    breadcrumbs,
                })
            })
            .collect()
    }

    fn distance_left(&self, from: Vec2) -> usize {
        self.breadcrumbs
            .iter()
            .rev()
            .enumerate()
            .find_map(|(distance, pos)| (*pos == from).then_some(distance))
            .expect("Position from is not on track")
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
            if !visited.contains(&next.position()) {
                queue.push(next);
            }
        }
    }

    None
}

fn cheated_paths(
    walls: &Set,
    start: Vec2,
    end: Vec2,
    picoseconds: usize,
    threshold: usize,
) -> usize {
    let mut queue = BinaryHeap::new();
    let mut visited = HashSet::new();
    let mut paths = 0;

    let track = track_path(walls, start, end).expect("no path found");

    queue.push(Node {
        cost: 0,
        cheated: false,
        breadcrumbs: vec![start],
    });

    let max_cost = track.cost - threshold;

    while let Some(node) = queue.pop() {
        visited.insert(node.position());

        for next in node.cheated_neighbours(&track.breadcrumbs, picoseconds) {
            if next.cheated {
                if next.cost + track.distance_left(next.position()) <= max_cost {
                    paths += 1;
                }

                continue;
            }

            if !visited.contains(&next.position()) && next.cost <= max_cost {
                queue.push(next);
            }
        }
    }

    paths
}

fn part_one(file: &str, threshold: usize) -> usize {
    let (walls, start, end) = parse_puzzle(file);

    cheated_paths(&walls, start, end, 2, threshold)
}

fn part_two(file: &str, threshold: usize) -> usize {
    let (walls, start, end) = parse_puzzle(file);

    cheated_paths(&walls, start, end, 20, threshold)
}

fn main() {
    let input = include_str!("../resources/input");

    println!("Part one answer: {}", part_one(input, 100));
    println!("Part two answer: {}", part_two(input, 100));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        assert_eq!(part_one(include_str!("../resources/example"), 20), 5);
    }

    #[test]
    fn test_part_two() {
        assert_eq!(
            part_two(include_str!("../resources/example"), 50),
            32 + 31 + 29 + 39 + 25 + 23 + 20 + 19 + 12 + 14 + 12 + 22 + 4 + 3
        );
    }
}
