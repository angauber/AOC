#![feature(let_chains)]

use std::collections::{HashMap, VecDeque};

use itertools::Itertools;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct Position(usize, usize);

#[derive(Debug)]
enum Direction {
    Right,
    Down,
}

impl Position {
    fn shift_by(&self, direction: &Direction, by: usize) -> Self {
        match direction {
            Direction::Right => Position(self.0 + by, self.1),
            Direction::Down => Position(self.0, self.1 + by),
        }
    }
}

#[derive(Debug)]
struct Wall {
    start: Position,
    direction: Direction,
    length: usize,
    current: usize,
}

impl Iterator for Wall {
    type Item = Position;

    fn next(&mut self) -> Option<Self::Item> {
        self.current += 1;

        (self.current <= self.length)
            .then_some(self.start.shift_by(&self.direction, self.current - 1))
    }
}

impl TryInto<Wall> for (Position, Position) {
    type Error = &'static str;

    fn try_into(self) -> Result<Wall, Self::Error> {
        let (left, right) = self;

        let delta_x = right.0 as isize - left.0 as isize;
        let delta_y = right.1 as isize - left.1 as isize;
        let delta = (delta_x, delta_y);

        match delta {
            (dx, dy) if dx == dy => Err("Invalid wall of size 0"),
            (dx, 0) => Ok(Wall {
                start: match dx > 0 {
                    true => left,
                    false => right,
                },
                direction: Direction::Right,
                length: dx.unsigned_abs() + 1,
                current: 0,
            }),
            (0, dy) => Ok(Wall {
                start: match dy > 0 {
                    true => left,
                    false => right,
                },
                direction: Direction::Down,
                length: dy.unsigned_abs() + 1,
                current: 0,
            }),
            _ => Err("Invalid non linear wall"),
        }
    }
}

fn parse_walls(line: &str) -> Vec<Wall> {
    line.split(" -> ")
        .map(|pos| pos.split_once(',').unwrap())
        .map(|(col, row)| Position(col.parse::<usize>().unwrap(), row.parse::<usize>().unwrap()))
        .tuple_windows()
        .map(|(left, right)| (left, right).try_into().unwrap())
        .collect()
}

#[derive(PartialEq, Eq, Debug)]
enum Element {
    Sand,
    Rock,
}

enum Bottom {
    Endless(usize),
    Floor(usize),
}

enum BottomType {
    Endless,
    Floor,
}

impl BottomType {
    fn with_bound(&self, bound: usize) -> Bottom {
        match self {
            BottomType::Endless => Bottom::Endless(bound),
            BottomType::Floor => Bottom::Floor(bound + 2),
        }
    }
}

#[derive(Default)]
struct SandSimulation {
    elements: HashMap<Position, Element>,
}

impl SandSimulation {
    fn register_walls(mut self, walls: Vec<Wall>) -> Self {
        for wall in walls {
            for pos in wall {
                self.elements.insert(pos, Element::Rock);
            }
        }

        self
    }

    fn run(mut self, position: Position, bottom: BottomType) -> Self {
        let max_depth = self
            .elements
            .keys()
            .map(|position| position.1)
            .max()
            .unwrap();

        while let Some(rest) = self.emite_particle(position.clone(), bottom.with_bound(max_depth)) {
            println!("Particle rested on {:?}", rest);
        }

        self
    }

    fn rested_particles(&self) -> usize {
        self.elements
            .values()
            .filter(|&element| element == &Element::Sand)
            .count()
    }

    fn emite_particle(&mut self, position: Position, bottom: Bottom) -> Option<Position> {
        let Position(x, y) = position;

        // The particle is falling out
        if let Bottom::Endless(depth_limit) = bottom && y > depth_limit {
            return None;
        }

        // The particle current position is already occupied
        if self.elements.contains_key(&position) {
            return None;
        }

        let support_positions = [
            Position(x, y + 1),
            Position(x - 1, y + 1),
            Position(x + 1, y + 1),
        ];
        let mut available_positions: VecDeque<Position> = support_positions
            .into_iter()
            .filter(|p| {
                !self.elements.contains_key(p)
                    && match bottom {
                        Bottom::Floor(n) => n > p.1,
                        _ => true,
                    }
            })
            .collect();

        // The particle comes to rest
        if available_positions.is_empty() {
            self.elements.insert(position.clone(), Element::Sand);

            return Some(position);
        }

        // The particle falls down to the first available spot
        self.emite_particle(available_positions.pop_front().unwrap(), bottom)
    }
}

fn part_one(file: &str) -> usize {
    SandSimulation::default()
        .register_walls(file.lines().flat_map(parse_walls).collect())
        .run(Position(500, 0), BottomType::Endless)
        .rested_particles()
}

fn part_two(file: &str) -> usize {
    SandSimulation::default()
        .register_walls(file.lines().flat_map(parse_walls).collect())
        .run(Position(500, 0), BottomType::Floor)
        .rested_particles()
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
        assert_eq!(part_one(input), 24);
    }

    #[test]
    fn test_part_two() {
        let input = include_str!("../resources/example");
        assert_eq!(part_two(input), 0);
    }
}
