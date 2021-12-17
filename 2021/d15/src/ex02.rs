use std::fs;
use std::env;
use std::cmp::Ordering;
use std::collections::{HashMap,BinaryHeap};

type Position = (usize, usize);

#[derive(Copy, Clone, Eq, PartialEq)]
struct State {
    cost: usize,
    position: Position,
}

// The priority queue depends on `Ord`.
// Explicitly implement the trait so the queue becomes a min-heap
// instead of a max-heap.
impl Ord for State {
    fn cmp(&self, other: &Self) -> Ordering {
        // Notice that the we flip the ordering on costs.
        // In case of a tie we compare positions - this step is necessary
        // to make implementations of `PartialEq` and `Ord` consistent.
        other.cost.cmp(&self.cost)
            .then_with(|| self.position.cmp(&other.position))
    }
}

// `PartialOrd` needs to be implemented as well.
impl PartialOrd for State {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

fn neighbours(position: Position, row_size: usize, col_size: usize) -> Vec<Position> {
    vec![
        match position.0 > 0 {
            true => Some((position.0 - 1, position.1)),
            false => None,
        },
        match position.0 < row_size  {
            true => Some((position.0 + 1, position.1)),
            false => None,
        },
        match position.1 > 0 {
            true => Some((position.0, position.1 - 1)),
            false => None,
        },
        match position.1 < col_size {
            true => Some((position.0, position.1 + 1)),
            false => None,
        },

    ]
        .iter()
        .filter(|nb| nb.is_some())
        .map(|nb| nb.unwrap())
        .collect()
}

fn expand(map: &mut Vec<Vec<usize>>, multiplier: usize) {
    let rows = map.len();
    let cols = map[0].len();

    map.resize(rows * multiplier, vec![0; cols * multiplier]);

    for i in 0..rows*multiplier {
        if i < rows {
            map[i].resize(cols * multiplier, 0);
        }

        for j in 0..cols*multiplier {
            if i < rows && j < cols {
                continue;
            }

            map[i][j] = map[i % rows][j % cols] + i / rows + j / cols;

            if map[i][j] > 9 {
                map[i][j] %= 10;
                map[i][j] += 1;
            }
        }
    }
}

fn ex(file: String) -> usize {
    let mut risk_map: Vec<Vec<usize>> = file.lines()
        .map(|line| line.chars().map(|risk| risk.to_digit(10).unwrap() as usize).collect())
        .collect();

    expand(&mut risk_map, 5);

    let goal_position: Position = (risk_map.len() - 1, risk_map[0].len() - 1);
    let mut cost_map: HashMap<Position, usize> = HashMap::new();
    let mut queue = BinaryHeap::new();

    cost_map.insert((0, 0), 0);
    queue.push(State { cost: 0, position: (0, 0)});

    while let Some(State {cost, position}) = queue.pop() {
        if position == goal_position {
            return cost;
        }

        if cost > *cost_map.get(&position).unwrap_or(&cost) {
            continue;
        }

        for neighbour in neighbours(position, goal_position.0, goal_position.1) {
            let next = State {
                cost: cost + risk_map[neighbour.0][neighbour.1],
                position: neighbour
            };

            if next.cost < *cost_map.get(&next.position).unwrap_or(&(next.cost + 1)) {
                *cost_map.entry(next.position).or_insert(0) = next.cost;
                queue.push(next);
            }
        }
    }

    0
}

fn main() {
    let args: Vec<String> = env::args().collect();

    match args.len() {
        2 => println!("{}", ex(fs::read_to_string(&args[1]).expect("Something went wrong reading the file"))),
        _ => println!("Missing input file !"),
    }
}
