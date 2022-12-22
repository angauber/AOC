#![feature(let_chains)]

use std::collections::HashMap;

use itertools::Itertools;

#[derive(Hash, PartialEq, Eq, Debug, Clone, Copy)]
struct Position(usize, usize);

#[derive(Debug, Clone, Copy)]
enum Tile {
    Open,
    Wall,
}

type Map = HashMap<Position, Tile>;

#[derive(Debug, Clone)]
enum Turn {
    Left,
    Right,
}

impl TryInto<Turn> for String {
    type Error = &'static str;

    fn try_into(self) -> Result<Turn, Self::Error> {
        match self.as_str() {
            "L" => Ok(Turn::Left),
            "R" => Ok(Turn::Right),
            _ => Err("invalid turn value"),
        }
    }
}

#[derive(Debug, Clone)]
enum Instruction {
    Move(usize),
    Turn(Turn),
}

impl FromIterator<char> for Instruction {
    fn from_iter<T: IntoIterator<Item = char>>(iter: T) -> Self {
        let instruction: String = iter.into_iter().collect();

        match instruction.parse() {
            Ok(nb) => Instruction::Move(nb),
            Err(_) => Instruction::Turn(instruction.try_into().unwrap()),
        }
    }
}

enum Face {
    Up,
    Right,
    Down,
    Left,
}

impl Face {
    fn value(&self) -> usize {
        match self {
            Face::Right => 0,
            Face::Down => 1,
            Face::Left => 2,
            Face::Up => 3,
        }
    }

    fn turn(&self, turn: &Turn) -> Face {
        match (self, turn) {
            (Face::Left, Turn::Right) | (Face::Right, Turn::Left) => Face::Up,
            (Face::Right, Turn::Right) | (Face::Left, Turn::Left) => Face::Down,
            (Face::Down, Turn::Left) | (Face::Up, Turn::Right) => Face::Right,
            (Face::Down, Turn::Right) | (Face::Up, Turn::Left) => Face::Left,
        }
    }
}

impl Position {
    fn step_forward(&self, facing: &Face) -> Position {
        match facing {
            Face::Right => Position(self.0, self.1 + 1),
            Face::Down => Position(self.0 + 1, self.1),
            Face::Left => Position(self.0, self.1 - 1),
            Face::Up => Position(self.0 - 1, self.1),
        }
    }

    fn step_backward(&self, facing: &Face) -> Position {
        match facing {
            Face::Right => Position(self.0, self.1 - 1),
            Face::Down => Position(self.0 - 1, self.1),
            Face::Left => Position(self.0, self.1 + 1),
            Face::Up => Position(self.0 + 1, self.1),
        }
    }
}

struct GrovePositioningSystem {
    map: Map,
    instructions: Vec<Instruction>,
    face: Face,
    position: Position,
}

impl GrovePositioningSystem {
    fn new(map: Map, instructions: Vec<Instruction>, start: Position) -> Self {
        GrovePositioningSystem {
            map,
            instructions,
            face: Face::Right,
            position: start,
        }
    }

    fn run(mut self) -> Self {
        for instruction in self.instructions.clone() {
            match instruction {
                Instruction::Turn(t) => self.turn(&t),
                Instruction::Move(m) => self.advance(m),
            }
        }

        self
    }

    fn decrypt(self) -> usize {
        1000 * self.position.0 + 4 * self.position.1 + self.face.value()
    }

    fn turn(&mut self, turn: &Turn) {
        self.face = self.face.turn(turn);
    }

    fn advance(&mut self, steps: usize) {
        let mut i = 0;

        while let Some(next_position) = self.step() && i < steps {
            self.position = next_position;
            i += 1;
        }
    }

    fn step(&self) -> Option<Position> {
        let (next_position, next_tile) = self.facing_tile();

        match next_tile {
            Tile::Open => Some(next_position),
            Tile::Wall => None,
        }
    }

    fn facing_tile(&self) -> (Position, Tile) {
        let forward = self.position.step_forward(&self.face);

        match self.map.get(&forward) {
            Some(next_tile) => (forward, *next_tile),
            None => {
                // the forward tile does not seem to exists on our map
                // we have to iterate backwardas to find the last tile
                let mut wrap = self.map.get_key_value(&self.position).unwrap();

                while let Some((backward_position, backward_index)) =
                    self.map.get_key_value(&wrap.0.step_backward(&self.face))
                {
                    wrap = (backward_position, backward_index);
                }

                (*wrap.0, *wrap.1)
            }
        }
    }
}

fn parse_map(grid: &str) -> (Map, Position) {
    let tiles: Vec<_> = grid
        .lines()
        .enumerate()
        .flat_map(|(row_index, row)| {
            row.chars()
                .enumerate()
                .filter_map(move |(col_index, character)| match character {
                    '.' => Some((Position(row_index + 1, col_index + 1), Tile::Open)),
                    '#' => Some((Position(row_index + 1, col_index + 1), Tile::Wall)),
                    _ => None,
                })
        })
        .collect();

    let start = tiles.first().unwrap().0;

    (tiles.into_iter().collect(), start)
}

fn parse_instructions(path: &str) -> Vec<Instruction> {
    path.chars()
        .group_by(|&character| character.is_ascii_digit())
        .into_iter()
        .map(|(_, characters)| characters.collect())
        .collect()
}

fn part_one(file: &str) -> usize {
    let (grid, path) = file.trim_matches('\n').split_once("\n\n").unwrap();

    let (map, start) = parse_map(grid);
    let instructions = parse_instructions(path);

    GrovePositioningSystem::new(map, instructions, start)
        .run()
        .decrypt()
}

fn part_two(file: &str) -> usize {
    0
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
        assert_eq!(part_one(input), 6032);
    }

    #[test]
    fn test_part_two() {
        let input = include_str!("../resources/example");
        assert_eq!(part_two(input), 0);
    }
}
