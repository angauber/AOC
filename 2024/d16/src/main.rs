use std::cmp::Ordering;
use std::collections::BinaryHeap;
use std::collections::HashMap;
use std::collections::HashSet;

type Vec2 = (isize, isize);
type Set = HashSet<Vec2>;

#[derive(Copy, Clone, Eq, PartialEq, Hash)]
enum Orientation {
    North,
    East,
    South,
    West,
}

impl Orientation {
    pub fn vec2(&self) -> Vec2 {
        match self {
            Self::North => (-1, 0),
            Self::East => (0, 1),
            Self::South => (1, 0),
            Self::West => (0, -1),
        }
    }

    pub fn clockwise(&self) -> Self {
        match self {
            Self::North => Self::East,
            Self::East => Self::South,
            Self::South => Self::West,
            Self::West => Self::North,
        }
    }

    pub fn counter_clockwise(&self) -> Self {
        match self {
            Self::North => Self::West,
            Self::West => Self::South,
            Self::South => Self::East,
            Self::East => Self::North,
        }
    }
}

#[derive(Copy, Clone, Eq, PartialEq)]
struct Reindeer {
    cost: usize,
    position: Vec2,
    orientation: Orientation,
}

impl Ord for Reindeer {
    fn cmp(&self, other: &Self) -> Ordering {
        other
            .cost
            .cmp(&self.cost)
            .then_with(|| self.position.cmp(&other.position))
    }
}

impl PartialOrd for Reindeer {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Reindeer {
    pub fn forward(&self) -> Reindeer {
        Reindeer {
            cost: self.cost + 1,
            position: add(self.position, self.orientation.vec2()),
            orientation: self.orientation,
        }
    }

    pub fn clockwise(&self) -> Reindeer {
        Reindeer {
            cost: self.cost + 1000,
            position: self.position,
            orientation: self.orientation.clockwise(),
        }
    }

    pub fn counter_clockwise(&self) -> Reindeer {
        Reindeer {
            cost: self.cost + 1000,
            position: self.position,
            orientation: self.orientation.counter_clockwise(),
        }
    }

    pub fn key(&self) -> (Vec2, Orientation) {
        (self.position, self.orientation)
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

fn reindeer_neighbours(reindeer: &Reindeer, walls: &Set) -> Vec<Reindeer> {
    let clockwise = reindeer.clockwise();
    let counter_clockwise = reindeer.counter_clockwise();
    let forward = reindeer.forward();

    if walls.contains(&forward.position) {
        return vec![clockwise, counter_clockwise];
    }

    vec![forward, clockwise, counter_clockwise]
}

fn cheapest_path(walls: &Set, start: Vec2, end: Vec2) -> Option<usize> {
    let mut queue = BinaryHeap::new();
    let mut visited = HashSet::new();

    queue.push(Reindeer {
        cost: 0,
        position: start,
        orientation: Orientation::East,
    });

    while let Some(reindeer) = queue.pop() {
        visited.insert(reindeer.key());

        if reindeer.position == end {
            return Some(reindeer.cost);
        }

        for next in reindeer_neighbours(&reindeer, walls) {
            if !visited.contains(&next.key()) {
                queue.push(next);
            }
        }
    }

    None
}

fn part_one(file: &str) -> usize {
    let (walls, reindeer, goal) = parse_puzzle(file);

    cheapest_path(&walls, reindeer, goal).expect("reindeer stuck")
}

fn part_two(file: &str) -> usize {
    0
}

fn main() {
    let input = include_str!("../resources/input");

    // 91460 is too high
    println!("Part one answer: {:?}", part_one(input));
    println!("Part two answer: {:?}", part_two(input));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        assert_eq!(part_one(include_str!("../resources/example")), 7036);
        assert_eq!(part_one(include_str!("../resources/second_example")), 11048);
    }

    #[test]
    fn test_part_two() {
        let input = include_str!("../resources/example");
        assert_eq!(part_two(input), 0);
    }
}
