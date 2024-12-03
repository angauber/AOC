use regex::Regex;

fn parse_pairs(tokens: &str, with_instructions: bool) -> Vec<(usize, usize)> {
    let mut enabled = true;
    let mut pairs: Vec<(usize, usize)> = Vec::new();

    let re = Regex::new(r"mul\(\d{1,3},\d{1,3}\)|do\(\)|don't\(\)").unwrap();

    for token in re.find_iter(tokens).map(|m| m.as_str()) {
        if token == "do()" {
            enabled = true;
            continue;
        }

        if token == "don't()" {
            enabled = false;
            continue;
        }

        if with_instructions && !enabled {
            continue;
        }

        let (left_operand, right_operand) = token[4..token.len() - 1]
            .split_once(',')
            .expect("expetcted two operands");

        pairs.push((
            left_operand.parse().unwrap(),
            right_operand.parse().unwrap(),
        ));
    }

    pairs
}

fn part_one(file: &str) -> usize {
    parse_pairs(file, false)
        .iter()
        .map(|(left, right)| left * right)
        .sum()
}

fn part_two(file: &str) -> usize {
    parse_pairs(file, true)
        .iter()
        .map(|(left, right)| left * right)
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
        let input = include_str!("../resources/example_one");
        assert_eq!(part_one(input), 161);
    }

    #[test]
    fn test_part_two() {
        let input = include_str!("../resources/example_two");
        assert_eq!(part_two(input), 48);
    }
}
