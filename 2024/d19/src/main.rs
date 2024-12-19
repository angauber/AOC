use std::collections::{HashMap, HashSet};

type Set = HashSet<String>;

fn parse_puzzle(puzzle: &str) -> (Set, Vec<String>) {
    let (towels, designs) = puzzle.split_once("\n\n").unwrap();

    (
        towels.split(", ").map(|towel| towel.to_string()).collect(),
        designs.lines().map(|design| design.to_string()).collect(),
    )
}

fn is_valid_towel_design(towels: &Set, design: &str, cache: &mut HashMap<String, bool>) -> bool {
    let usable_towels: Set = towels
        .clone()
        .into_iter()
        .filter(|towel| design.starts_with(&towel.to_string()))
        .collect();

    if design.is_empty() {
        return true;
    }

    if usable_towels.is_empty() {
        return false;
    }

    if let Some(hit) = cache.get(design) {
        return *hit;
    }

    for towel in usable_towels {
        if is_valid_towel_design(towels, &design[towel.len()..], cache) {
            cache.insert(design.to_string(), true);
            return true;
        }
    }

    cache.insert(design.to_string(), false);
    false
}

fn design_arrangements(towels: &Set, design: &str, cache: &mut HashMap<String, usize>) -> usize {
    let usable_towels: Set = towels
        .clone()
        .into_iter()
        .filter(|towel| design.starts_with(&towel.to_string()))
        .collect();

    if design.is_empty() {
        return 1;
    }

    if usable_towels.is_empty() {
        return 0;
    }

    if let Some(hit) = cache.get(design) {
        return *hit;
    }

    let mut arrangements = 0;

    for towel in usable_towels {
        let towel_arrangements = design_arrangements(towels, &design[towel.len()..], cache);
        arrangements += towel_arrangements;
    }

    cache.insert(design.to_string(), arrangements);
    arrangements
}

fn part_one(file: &str) -> usize {
    let (towels, designs) = parse_puzzle(file);

    designs
        .into_iter()
        .filter(|design| is_valid_towel_design(&towels, design, &mut HashMap::new()))
        .count()
}

fn part_two(file: &str) -> usize {
    let (towels, designs) = parse_puzzle(file);

    // answer > 187467625664685

    designs
        .into_iter()
        .map(|design| design_arrangements(&towels, &design, &mut HashMap::new()))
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
        assert_eq!(part_one(input), 6);
    }

    #[test]
    fn test_part_two() {
        let input = include_str!("../resources/example");
        assert_eq!(part_two(input), 16);
    }
}
