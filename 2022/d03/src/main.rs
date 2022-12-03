use itertools::Itertools;
use std::collections::HashSet;

fn priority(item: char) -> u32 {
    match item.is_lowercase() {
        true => item as u32 - 96,
        false => item as u32 - 38,
    }
}

fn part_one(file: &str) -> u32 {
    file.lines()
        .map(|bag| bag.split_at(bag.len() / 2))
        .map(|(c0, c1)| {
            let c0_set: HashSet<char> = c0.chars().collect();

            priority(c1.chars().find(|c| c0_set.contains(c)).unwrap())
        })
        .sum()
}

fn part_two(file: &str) -> u32 {
    file.lines()
        .tuples()
        .map(|(bag_0, bag_1, bag_2)| {
            let bag_0_set: HashSet<char> = bag_0.chars().collect();
            let bag_1_set: HashSet<char> = bag_1.chars().collect();

            priority(
                bag_2
                    .chars()
                    .find(|c| bag_0_set.contains(c) && bag_1_set.contains(c))
                    .unwrap(),
            )
        })
        .sum()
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
        assert_eq!(part_one(&input), 157);
    }

    #[test]
    fn test_part_two() {
        let input = include_str!("../resources/example");
        assert_eq!(part_two(&input), 70);
    }
}
