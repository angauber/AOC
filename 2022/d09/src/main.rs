use core::panic;
use std::cmp::max;
use std::collections::HashSet;

use CardinalDirection::*;

#[derive(Debug)]
enum CardinalDirection {
    North,
    East,
    South,
    West,
}

impl CardinalDirection {
    pub fn get_shift(&self) -> (i32, i32) {
        match self {
            North => (1, 0),
            East => (0, 1),
            South => (-1, 0),
            West => (0, -1),
        }
    }
}

impl TryFrom<&str> for CardinalDirection {
    type Error = &'static str;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        match value {
            "U" => Ok(North),
            "R" => Ok(East),
            "D" => Ok(South),
            "L" => Ok(West),
            _ => Err("Invalid value for CardinalDiretion"),
        }
    }
}

#[derive(Default, Clone, PartialEq, Eq, Hash, Debug)]
struct Position {
    row: i32,
    col: i32,
}

impl Position {
    pub fn shift(&self, (row_shift, col_shift): (i32, i32)) -> Self {
        Position {
            row: self.row + row_shift,
            col: self.col + col_shift,
        }
    }

    pub fn stick_to(&self, head: &Position) -> Self {
        match self.grid_distance(head) {
            0 | 1 => self.clone(),
            2 => self.choose_from_neighbours(head),
            _ => panic!("The tail is to far from the head !"),
        }
    }

    pub fn grid_distance(&self, other: &Position) -> usize {
        max((self.row - other.row).abs(), (self.col - other.col).abs())
            .abs()
            .try_into()
            .unwrap()
    }

    pub fn neighbours(&self) -> Vec<Position> {
        let mut neighbours = vec![];

        for row_modifier in -1..=1 {
            for col_modifier in -1..=1 {
                if row_modifier != 0 || col_modifier != 0 {
                    neighbours.push(self.shift((row_modifier, col_modifier)));
                }
            }
        }

        neighbours
    }

    fn cross(&self, other: &Position) -> bool {
        self.row == other.row || self.col == other.col
    }

    fn choose_from_neighbours(&self, head: &Position) -> Position {
        let mut in_range = head
            .neighbours()
            .into_iter()
            .filter(|neighbour| self.grid_distance(neighbour) == 1);

        in_range
            .clone()
            .find(|neighbour| head.cross(neighbour))
            .or_else(|| in_range.next())
            .unwrap()
    }
}

#[derive(Debug)]
struct Instruction {
    direction: CardinalDirection,
    count: usize,
}

impl Instruction {
    fn new(direction: CardinalDirection, count: usize) -> Self {
        Instruction { direction, count }
    }
}

#[derive(Clone, Debug)]
struct Rope {
    knots: Vec<Position>,
}

impl Rope {
    pub fn new(length: usize) -> Self {
        Rope {
            knots: vec![Position::default(); length],
        }
    }

    pub fn shift(&mut self, shift: (i32, i32)) {
        let (head, rest) = self.knots.split_first_mut().unwrap();

        *head = head.shift(shift);

        let mut front_knot = head;

        for knot in rest {
            *knot = knot.stick_to(front_knot);
            front_knot = knot;
        }
    }

    pub fn tail(&self) -> Position {
        self.knots.last().unwrap().clone()
    }
}

struct RopeSimulation {
    rope: Rope,
    tail_history: Vec<Position>,
}

impl RopeSimulation {
    pub fn new(rope_length: usize) -> Self {
        RopeSimulation {
            rope: Rope::new(rope_length),
            tail_history: vec![Position::default()],
        }
    }

    pub fn apply(&mut self, instruction: Instruction) {
        for _ in 0..instruction.count {
            self.rope.shift(instruction.direction.get_shift());
            self.tail_history.push(self.rope.tail());
        }
    }

    pub fn tail_unique_positions_count(&self) -> usize {
        self.tail_history
            .clone()
            .into_iter()
            .collect::<HashSet<Position>>()
            .len()
    }
}

fn parse_instructions(file: &str) -> Vec<Instruction> {
    file.lines()
        .map(|line| line.split_once(' ').unwrap())
        .map(|(direction, count)| {
            Instruction::new(
                CardinalDirection::try_from(direction).unwrap(),
                count.parse().unwrap(),
            )
        })
        .collect()
}

fn part_one(file: &str) -> usize {
    let mut simulation = RopeSimulation::new(2);

    for instruction in parse_instructions(file) {
        simulation.apply(instruction);
    }

    simulation.tail_unique_positions_count()
}

fn part_two(file: &str) -> usize {
    let mut simulation = RopeSimulation::new(10);

    for instruction in parse_instructions(file) {
        simulation.apply(instruction);
    }

    simulation.tail_unique_positions_count()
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
        assert_eq!(part_one(input), 13);
    }

    #[test]
    fn test_part_two() {
        let input = include_str!("../resources/example");
        assert_eq!(part_two(input), 1);
    }
}
