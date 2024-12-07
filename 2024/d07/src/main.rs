fn parse_puzzle(puzzle: &str) -> Vec<(isize, Vec<isize>)> {
    puzzle
        .lines()
        .map(|line| line.split_once(": ").unwrap())
        .map(|(total, operands)| {
            (
                total.parse().unwrap(),
                operands
                    .split_whitespace()
                    .map(|operand| operand.parse().unwrap())
                    .collect(),
            )
        })
        .collect()
}

fn is_valid_equation(
    expected: isize,
    result: isize,
    operands: &[isize],
    operators: &[char],
) -> bool {
    if operands.is_empty() {
        return result == expected;
    }

    for operator in operators {
        let next = match operator {
            '+' => result + operands[0],
            '*' => result * operands[0],
            '|' => (result.to_string() + &operands[0].to_string())
                .parse()
                .unwrap(),
            _ => panic!("unexpected operator"),
        };

        if is_valid_equation(expected, next, &operands[1..], operators) {
            return true;
        }
    }

    false
}

fn part_one(file: &str) -> usize {
    let equations = parse_puzzle(file);
    let operators = ['+', '*'];

    equations
        .iter()
        .filter(|(result, operands)| {
            is_valid_equation(*result, operands[0], &operands[1..], &operators)
        })
        .map(|(result, _)| *result as usize)
        .sum()
}

fn part_two(file: &str) -> usize {
    let equations = parse_puzzle(file);
    let operators = ['+', '*', '|'];

    equations
        .iter()
        .filter(|(result, operands)| {
            is_valid_equation(*result, operands[0], &operands[1..], &operators)
        })
        .map(|(result, _)| *result as usize)
        .sum()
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
        assert_eq!(part_one(input), 3749);
    }

    #[test]
    fn test_part_two() {
        let input = include_str!("../resources/example");
        assert_eq!(part_two(input), 11387);
    }
}
