use itertools::Itertools;
use std::cmp::Reverse;
use std::collections::HashMap;

fn containers_stash(file: &str) -> Vec<(usize, usize)> {
    file.lines()
        .map(|line| line.parse().unwrap())
        .collect::<Vec<usize>>()
        .iter()
        .fold(HashMap::new(), |mut stash, &container| {
            *stash.entry(container).or_insert(0) += 1;
            stash
        })
        .into_iter()
        .collect()
}

fn part_one(file: &str) -> usize {
    containers_stash(file)
        .into_iter()
        .sorted_by_key(|a| Reverse(a.1))
        .take(3)
        .map(|(k, _v)| k)
        .product()
}

fn part_two(file: &str) -> usize {
    containers_stash(file)
        .into_iter()
        .sorted_by_key(|a| a.1)
        .take(3)
        .map(|(k, _v)| k)
        .product()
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
        assert_eq!(part_one(input), 186276);
    }

    #[test]
    fn test_part_two() {
        let input = include_str!("../resources/example");
        assert_eq!(part_two(input), 193050);
    }
}
