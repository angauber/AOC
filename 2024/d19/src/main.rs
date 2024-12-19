use std::collections::{HashMap, HashSet, LinkedList};

type Set = HashSet<String>;

fn parse_puzzle(puzzle: &str) -> (Set, Vec<String>) {
    let (towels, designs) = puzzle.split_once("\n\n").unwrap();

    (towels.split(", ").map(|towel| towel.to_string()).collect(), designs.lines().map(|design| design.to_string()).collect())
}

fn is_valid_towel_design(towels: &Set, design: &str) -> bool {
    let usable_towels: Set = towels
        .clone()
        .into_iter()
        .filter(|towel| design.contains(&towel.to_string()))
        .collect();

    if design.is_empty() {
        return true;
    }

    if usable_towels.is_empty() {
        return false;
    }

    // for each usable towel
        // remove the first occurence in the design
        // 

    println!("found {}/{} usable towels for design {}", usable_towels.len(), towels.len(), design);

    false
    //
}

fn part_one(file: &str) -> usize {
    let (towels, designs) = parse_puzzle(file);

//    println!("towels: {:?}", towels);
//    println!("designs: {:?}", designs);

    // answer < 400

    let mut valid = 0;

    for design in designs {
        println!("testing design {}", design);
        if is_valid_towel_design(&towels, &design) {
            valid += 1;
        }
    }

//    designs.into_iter().filter(|design| is_valid_towel_design(&towels, design, "")).count()

    valid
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
        assert_eq!(part_one(input), 6);
    }

    #[test]
    fn test_part_two() {
        let input = include_str!("../resources/example");
        assert_eq!(part_two(input), 0);
    }
}
