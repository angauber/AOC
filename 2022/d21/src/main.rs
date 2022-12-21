use std::collections::HashMap;

use itertools::Itertools;

#[derive(Debug)]
enum Sign {
    Plus,
    Minus,
    Multiply,
    Divide,
}

impl TryInto<Sign> for &str {
    type Error = &'static str;

    fn try_into(self) -> Result<Sign, Self::Error> {
        match self {
            "+" => Ok(Sign::Plus),
            "-" => Ok(Sign::Minus),
            "*" => Ok(Sign::Multiply),
            "/" => Ok(Sign::Divide),
            _ => Err("Invalid sign"),
        }
    }
}

#[derive(Debug)]
enum Job {
    Operation(String, Sign, String),
    Number(usize),
}

fn parse_monkey(monkey: &str) -> (String, Job) {
    let (name, action) = monkey.split_once(": ").unwrap();

    let job = match action.parse::<usize>() {
        Ok(nb) => Job::Number(nb),
        Err(_) => {
            let (first_monkey, sign, second_monkey) =
                action.split_whitespace().tuples().next().unwrap();

            Job::Operation(
                first_monkey.to_string(),
                sign.try_into().unwrap(),
                second_monkey.to_string(),
            )
        }
    };

    (name.to_string(), job)
}

fn yell(monkey_name: &str, monkey_jobs: &HashMap<String, Job>) -> usize {
    let monkey = &monkey_jobs[monkey_name];

    match monkey {
        Job::Number(n) => *n,
        Job::Operation(left_monkey, sign, right_monkey) => {
            let left_monkey_screech = yell(left_monkey, monkey_jobs);
            let right_monkey_screech = yell(right_monkey, monkey_jobs);

            match sign {
                Sign::Plus => left_monkey_screech + right_monkey_screech,
                Sign::Minus => left_monkey_screech - right_monkey_screech,
                Sign::Multiply => left_monkey_screech * right_monkey_screech,
                Sign::Divide => left_monkey_screech / right_monkey_screech,
            }
        }
    }
}

fn part_one(file: &str) -> usize {
    let monkey_jobs: HashMap<String, Job> = file.lines().map(parse_monkey).collect();

    yell("root", &monkey_jobs)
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
        assert_eq!(part_one(input), 152);
    }

    #[test]
    fn test_part_two() {
        let input = include_str!("../resources/example");
        assert_eq!(part_two(input), 0);
    }
}
