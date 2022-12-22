use std::collections::HashMap;

use itertools::Itertools;

struct Position(usize, usize);

enum Tile {
    Open,
    Wall,
}

type Map = HashMap<Position, Tile>;

enum Turn {
    Left,
    Right,
}

enum Instruction {
    Move(usize),
    Turn(Turn),
}

enum Face {
    Up,
    Right,
    Down,
    Left,
}

struct GrovePositioningSystem {
    map: Map,
    instruction: Vec<Instruction>,
    position: Position,
    face: Face,
}

fn parse_map(grid: &str) -> Map {
    grid
}

fn parse_instructions(path: &str) -> Vec<Instruction> {
    path.chars().group_by(|&character| character.is_digit(10)).into_iter().map(|(_, characters)| characters.collect()).collect()
}

fn part_one(file: &str) -> usize {
    let (grid, path) = file.trim_matches('\n').split_once("\n\n").unwrap();

    let map = parse_map(grid);
    let instructions = parse_instructions(path);

    0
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
        assert_eq!(part_one(input), 0);
    }

    #[test]
    fn test_part_two() {
        let input = include_str!("../resources/example");
        assert_eq!(part_two(input), 0);
    }
}
