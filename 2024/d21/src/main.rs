#![feature(iter_map_windows)]

use crate::ControllerKind::{Directional, Numeric};
use std::{
    cmp::Ordering,
    collections::{BinaryHeap, HashMap, HashSet},
};

type Vec2 = (isize, isize);

fn parse_codes(codes: &str) -> Vec<String> {
    codes.lines().map(|code| code.to_string()).collect()
}

fn add((ax, ay): Vec2, (bx, by): Vec2) -> Vec2 {
    (ax + bx, ay + by)
}

fn directional_key(position: Vec2) -> Option<char> {
    let pad = HashMap::from([
        ((0, 1), '^'),
        ((0, 2), 'A'),
        ((1, 0), '<'),
        ((1, 1), 'v'),
        ((1, 2), '>'),
    ]);

    pad.get(&position).copied()
}

fn numeric_key(position: Vec2) -> Option<char> {
    let pad = HashMap::from([
        ((0, 0), '7'),
        ((0, 1), '8'),
        ((0, 2), '9'),
        ((1, 0), '4'),
        ((1, 1), '5'),
        ((1, 2), '6'),
        ((2, 0), '1'),
        ((2, 1), '2'),
        ((2, 2), '3'),
        ((3, 1), '0'),
        ((3, 2), 'A'),
    ]);

    pad.get(&position).copied()
}

#[derive(PartialEq, Eq, Clone, Copy, Debug)]
enum ControllerKind {
    Numeric,
    Directional,
}

impl ControllerKind {
    pub fn initial_position(&self) -> Vec2 {
        match self {
            Numeric => (3, 2),
            Directional => (0, 2),
        }
    }
}

#[derive(Eq, PartialEq, Clone, Debug)]
struct Controller {
    kind: ControllerKind,
    position: Vec2,
    visited: HashSet<Vec2>,
    output: String,
    sequence: String,
}

impl Ord for Controller {
    fn cmp(&self, other: &Self) -> Ordering {
        other.sequence.len().cmp(&self.sequence.len())
    }
}

impl PartialOrd for Controller {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Controller {
    pub fn new(kind: ControllerKind) -> Controller {
        Controller {
            kind,
            position: kind.initial_position(),
            visited: HashSet::from([kind.initial_position()]),
            output: String::new(),
            sequence: String::new(),
        }
    }

    pub fn key(&self, position: Vec2) -> Option<char> {
        match self.kind {
            Numeric => numeric_key(position),
            Directional => directional_key(position),
        }
    }

    pub fn neighbours(&self) -> Vec<Controller> {
        let sequence = "^>v<A";
        let key = self
            .key(self.position)
            .expect("invalid controller position");

        sequence
            .chars()
            .filter_map(|input| {
                let direction = match input {
                    'A' => (0, 0),
                    '^' => (-1, 0),
                    '>' => (0, 1),
                    'v' => (1, 0),
                    '<' => (0, -1),
                    _ => panic!("unexpected key"),
                };

                let next_position = add(self.position, direction);
                let next_key = self.key(next_position);

                next_key?;

                if input != 'A' && self.visited.contains(&next_position) {
                    return None;
                }

                let mut next_sequence = self.sequence.clone();
                let mut next_output = self.output.clone();
                let mut next_visited = self.visited.clone();

                next_visited.insert(next_position);
                next_sequence.push(input);

                if input == 'A' {
                    next_visited = HashSet::new();
                    next_output.push(key);
                }

                // ZigZag pruning
                let zigzags: usize = next_sequence
                    .split('A')
                    .last()
                    .unwrap()
                    .chars()
                    .map_windows(|[a, b]| if a == b { 0 } else { 1 })
                    .sum();

                if zigzags > 1 {
                    return None;
                }

                let neighbour = Controller {
                    kind: self.kind,
                    position: next_position,
                    visited: next_visited,
                    output: next_output,
                    sequence: next_sequence,
                };

                Some(neighbour)
            })
            .collect()
    }
}

fn shortest_sequences(controller: Controller, sequence: &str, sole: bool) -> Vec<Controller> {
    let mut queue = BinaryHeap::new();
    let mut visited = HashSet::new();
    let mut controllers: Vec<Controller> = vec![];

    queue.push(controller);

    while let Some(node) = queue.pop() {
        visited.insert(node.sequence.clone());

        if node.output == sequence {
            if !controllers.is_empty()
                && controllers
                    .iter()
                    .any(|ctrl| ctrl.sequence.len() < node.sequence.len())
            {
                break;
            }

            controllers.push(node);

            if sole {
                return controllers;
            }
            continue;
        }

        for next in node.neighbours() {
            if visited.contains(&next.sequence) {
                continue;
            }

            if !sequence.starts_with(&next.output) {
                continue;
            }

            queue.push(next);
        }
    }

    controllers
}

fn shortest_sequence(sequence: &str) -> usize {
    let controllers = shortest_sequences(Controller::new(ControllerKind::Numeric), sequence, false);
    let sequences: Vec<_> = controllers.iter().map(|c| c.sequence.clone()).collect();
    let mut min = 0;

    //    println!("found {} sequences for {}", sequences.len(), sequence);
    //    println!("seqs: {:?}", sequences);

    for sequence in sequences {
        let controller = Controller::new(ControllerKind::Directional);
        let controllers = shortest_sequences(controller, &sequence, false);
        let sequences: Vec<_> = controllers.iter().map(|c| c.sequence.clone()).collect();

        //      println!("found {} sequences for {}", sequences.len(), sequence);
        for sequence in sequences {
            let controller = Controller::new(ControllerKind::Directional);
            let controllers = shortest_sequences(controller, &sequence, true);
            let sequences: Vec<_> = controllers.iter().map(|c| c.sequence.clone()).collect();

            let sequence_len = sequences[0].len();

            if min == 0 || sequence_len < min {
                min = sequence_len;
                //                println!("found new shortest sequence with len {}", min);
            }
        }
    }

    min
}

fn code_complexity(code: &str) -> (usize, usize) {
    println!("cracking code `{}`", code);
    let numeric_code: usize = code[..code.len() - 1].parse().unwrap();
    let shortest_sequence = shortest_sequence(code);

    println!(
        "shortest_sequence: {} | numeric_code {}",
        shortest_sequence, numeric_code
    );

    (shortest_sequence, numeric_code)
}

fn part_one(file: &str) -> usize {
    let codes = parse_codes(file);

    codes
        .iter()
        .map(|code| code_complexity(code))
        .map(|(numeric_code, shortest_sequence)| numeric_code * shortest_sequence)
        .sum()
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
        assert_eq!(part_one(include_str!("../resources/example")), 126384);
    }
}
