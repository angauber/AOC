use std::{collections::HashMap, str::Lines};
use itertools::Itertools;

fn stack_number(index: usize) -> u8 {
    (index / 4) as u8 + 1
}

fn parse_line(line: &str) -> Vec<(u8, char)> {
    line
        .char_indices()
        .filter(|(_index, character)| character.is_alphabetic())
        .map(|(index, character)| (stack_number(index), character))
        .collect()
}

fn parse_instruction(line: &str) -> (u8, u8, u8) {
    line
        .split_whitespace()
        .map(|word| word.parse::<u8>())
        .filter(|nb| nb.is_ok())
        .map(|nb| nb.unwrap())
        .collect_tuple()
        .unwrap()
}

fn parse_input(file: &str) -> (HashMap<u8, Vec<char>>, Lines) {
    let (crates, instructions) = file.split_once("\n\n").unwrap();

    let stacks: HashMap<u8, Vec<char>> = crates
        .lines()
        .map(parse_line)
        .filter(|characters| characters.len() > 0)
        .rev()
        .fold(HashMap::new(), |mut stacks, characters| {
            characters.iter().for_each(|(stack_number, character)| {
                stacks.entry(*stack_number).or_insert(vec![]).push(*character)
            });

            stacks
        }).into();

    (stacks, instructions.lines())
}

fn part_one(file: &str) -> String {
    let (mut stacks, instructions) = parse_input(file);

    for instruction in instructions {
        let (count, from, to) = parse_instruction(instruction);

        for _ in 0..count {
            let letter = stacks.get_mut(&from).unwrap().pop().unwrap();

            stacks.get_mut(&to).unwrap().push(letter);
        }
    }

    stacks
        .iter()
        .sorted()
        .filter(|(_, stack)| stack.len() > 0)
        .fold(String::new(), |mut acc, (_, stack)| { acc.push(*stack.last().unwrap()); acc })
}

fn part_two(file: &str) -> String {
    let (mut stacks, instructions) = parse_input(file);

    for instruction in instructions {
        let (count, from, to) = parse_instruction(instruction);

        let from_stack = stacks.get_mut(&from).unwrap();
        let from_index = from_stack.len() - count as usize;

        let stack: Vec<char> = from_stack.drain(from_index..).collect();

        for letter in stack {
            stacks.get_mut(&to).unwrap().push(letter);
        }
    }

    stacks
        .iter()
        .sorted()
        .filter(|(_, stack)| stack.len() > 0)
        .fold(String::new(), |mut acc, (_, stack)| { acc.push(*stack.last().unwrap()); acc })

}

fn main() {
    let input = include_str!("../resources/input");

    println!("Part one answer: {:?}", part_one(&input));
    println!("Part two answer: {:?}", part_two(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let input = include_str!("../resources/example");
        assert_eq!(part_one(&input), "CMZ");
    }

    #[test]
    fn test_part_two() {
        let input = include_str!("../resources/example");
        assert_eq!(part_two(&input), "MCD");
    }
}
