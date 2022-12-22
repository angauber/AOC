use std::collections::HashMap;

use itertools::Itertools;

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

enum Job {
    Operation(String, Sign, String),
    Number(isize),
}

#[derive(Debug)]
enum Side {
    Left,
    Right,
}

#[derive(Debug)]
enum YourPosition {
    ThisNode,
    Side(Side),
    NotHere,
}

fn parse_monkey(monkey: &str) -> (String, Job) {
    let (name, action) = monkey.split_once(": ").unwrap();

    let job = match action.parse() {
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

fn yell(monkey_name: &str, monkey_jobs: &HashMap<String, Job>) -> isize {
    match &monkey_jobs[monkey_name] {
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

fn where_are_you(monkey_name: &str, monkey_jobs: &HashMap<String, Job>) -> YourPosition {
    match monkey_name {
        "humn" => YourPosition::ThisNode,
        _ => match &monkey_jobs[monkey_name] {
            Job::Number(_) => YourPosition::NotHere,
            Job::Operation(left_monkey, _, right_monkey) => {
                match (
                    where_are_you(left_monkey, monkey_jobs),
                    where_are_you(right_monkey, monkey_jobs),
                ) {
                    (YourPosition::NotHere, YourPosition::NotHere) => YourPosition::NotHere,
                    (YourPosition::NotHere, _) => YourPosition::Side(Side::Right),
                    (_, YourPosition::NotHere) => YourPosition::Side(Side::Left),
                    _ => panic!("invalid poistion"),
                }
            }
        },
    }
}

fn what_to_yell(
    monkey_name: &str,
    monkey_jobs: &HashMap<String, Job>,
    expected_value: isize,
) -> isize {
    match &monkey_jobs[monkey_name] {
        Job::Number(_) => expected_value,
        Job::Operation(left_monkey, sign, right_monkey) => {
            // find out if you are in the current sub tree (left or right)
            // if you are, resolve the equation using the expected value
            // if not, return the yelled value
            match where_are_you(monkey_name, monkey_jobs) {
                YourPosition::ThisNode => expected_value,
                YourPosition::NotHere => yell(monkey_name, monkey_jobs),
                YourPosition::Side(side) => match side {
                    Side::Left => {
                        let right_monkey_screech = yell(right_monkey, monkey_jobs);

                        // solves left value
                        let solved_value = match sign {
                            Sign::Plus => expected_value - right_monkey_screech,
                            Sign::Minus => expected_value + right_monkey_screech,
                            Sign::Multiply => expected_value / right_monkey_screech,
                            Sign::Divide => expected_value * right_monkey_screech,
                        };

                        what_to_yell(left_monkey, monkey_jobs, solved_value)
                    }
                    Side::Right => {
                        let left_monkey_screech = yell(left_monkey, monkey_jobs);

                        // solves right value
                        let solved_value = match sign {
                            Sign::Plus => expected_value - left_monkey_screech,
                            Sign::Minus => -(expected_value - left_monkey_screech),
                            Sign::Multiply => expected_value / left_monkey_screech,
                            Sign::Divide => (1 / expected_value) * left_monkey_screech,
                        };

                        what_to_yell(right_monkey, monkey_jobs, solved_value)
                    }
                },
            }
        }
    }
}

fn part_one(file: &str) -> isize {
    let monkey_jobs: HashMap<String, Job> = file.lines().map(parse_monkey).collect();

    yell("root", &monkey_jobs)
}

fn part_two(file: &str) -> isize {
    let monkey_jobs: HashMap<String, Job> = file.lines().map(parse_monkey).collect();

    match &monkey_jobs["root"] {
        Job::Number(_) => panic!("Invalid root state"),
        Job::Operation(left_monkey, _, right_monkey) => match where_are_you("root", &monkey_jobs) {
            YourPosition::Side(Side::Left) => {
                what_to_yell(left_monkey, &monkey_jobs, yell(right_monkey, &monkey_jobs))
            }
            YourPosition::Side(Side::Right) => {
                what_to_yell(right_monkey, &monkey_jobs, yell(left_monkey, &monkey_jobs))
            }
            _ => panic!("invalid root state"),
        },
    }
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
        assert_eq!(part_two(input), 301);
    }
}
