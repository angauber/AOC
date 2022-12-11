#![feature(int_roundings)]

use itertools::Itertools;
use std::collections::VecDeque;

enum Operand {
    Old,
    Number(usize),
}

impl Operand {
    pub fn from(&self, old: usize) -> usize {
        match self {
            Operand::Old => old,
            Operand::Number(nb) => *nb,
        }
    }
}

enum Operation {
    Add(Operand),
    Multiply(Operand),
}

impl Operation {
    pub fn apply_from(&self, old: usize) -> usize {
        match self {
            Operation::Add(operand) => old + operand.from(old),
            Operation::Multiply(operand) => old * operand.from(old),
        }
    }
}

struct Test {
    divisible_by: usize,
    throw_to: (usize, usize),
}

impl Test {
    pub fn new_monkey(&self, worry_level: usize) -> usize {
        match worry_level % self.divisible_by {
            0 => self.throw_to.0,
            _ => self.throw_to.1,
        }
    }
}

struct Monkey {
    items: VecDeque<usize>,
    operation: Operation,
    test: Test,
    inspections: usize,
}

impl Monkey {
    pub fn inspect(&mut self, keep_calm: bool, common_divisor: usize) -> Option<(usize, usize)> {
        self.items.pop_front().map(|item| {
            self.inspections += 1;

            let worry_after_operation = self.operation.apply_from(item);
            let worry_after_inspection = match keep_calm {
                true => worry_after_operation.div_floor(3),
                false => worry_after_operation,
            } % common_divisor;
            let new_monkey = self.test.new_monkey(worry_after_inspection);

            (new_monkey, worry_after_inspection)
        })
    }

    pub fn grab(&mut self, item: usize) {
        self.items.push_back(item);
    }
}

struct Game {
    monkeys: Vec<Monkey>,
    common_divisor: Option<usize>,
}

impl Game {
    pub fn new(monkeys: Vec<Monkey>) -> Self {
        Game {
            monkeys,
            common_divisor: None,
        }
    }

    pub fn play_round(&mut self, keep_calm: bool) {
        let common_divisor = match self.common_divisor {
            Some(divisor) => divisor,
            None => self.monkeys_common_divisor(),
        };

        for monkey in 0..self.monkeys.len() {
            while let Some((new_monkey, worry_level)) =
                self.monkeys[monkey].inspect(keep_calm, common_divisor)
            {
                self.monkeys[new_monkey].grab(worry_level);
            }
        }
    }

    pub fn most_active_monkeys_product(&self) -> usize {
        self.monkeys
            .iter()
            .map(|monkey| monkey.inspections)
            .sorted()
            .rev()
            .take(2)
            .product()
    }

    fn monkeys_common_divisor(&mut self) -> usize {
        let common_divisor = self
            .monkeys
            .iter()
            .map(|monkey| monkey.test.divisible_by)
            .product();

        self.common_divisor = Some(common_divisor);

        common_divisor
    }
}

fn parse_items(items: &str) -> VecDeque<usize> {
    items
        .split_once(':')
        .unwrap()
        .1
        .split(',')
        .map(|item| item.trim().parse().unwrap())
        .collect()
}

fn parse_operation(operation: &str) -> Operation {
    let (operation_operator, operation_operand) = operation
        .split_once(" new = old ")
        .unwrap()
        .1
        .split_once(' ')
        .unwrap();

    let operand = match operation_operand {
        "old" => Operand::Old,
        n => Operand::Number(n.parse().unwrap()),
    };

    match operation_operator {
        "+" => Operation::Add(operand),
        "*" => Operation::Multiply(operand),
        other => panic!("unsuported operation: {}", other),
    }
}

fn parse_test(condition: &str, if_true: &str, if_false: &str) -> Test {
    let operand = condition
        .split_once(" divisible by ")
        .unwrap()
        .1
        .parse()
        .unwrap();

    let parse_result = |result: &str| {
        result
            .split_once(" throw to monkey ")
            .unwrap()
            .1
            .parse()
            .unwrap()
    };

    Test {
        divisible_by: operand,
        throw_to: (parse_result(if_true), parse_result(if_false)),
    }
}

fn parse_monkey(monkey: &str) -> Monkey {
    let lines: Vec<&str> = monkey.lines().collect();

    Monkey {
        items: parse_items(lines[1]),
        operation: parse_operation(lines[2]),
        test: parse_test(lines[3], lines[4], lines[5]),
        inspections: 0,
    }
}

fn part_one(file: &str) -> usize {
    let mut game = Game::new(file.split("\n\n").map(parse_monkey).collect());

    (0..20).for_each(|_| game.play_round(true));

    game.most_active_monkeys_product()
}

fn part_two(file: &str) -> usize {
    let mut game = Game::new(file.split("\n\n").map(parse_monkey).collect());

    (0..10000).for_each(|_| game.play_round(false));

    game.most_active_monkeys_product()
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
        assert_eq!(part_one(input), 10605);
    }

    #[test]
    fn test_part_two() {
        let input = include_str!("../resources/example");
        assert_eq!(part_two(input), 2713310158);
    }
}
