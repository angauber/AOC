use std::{cmp::Reverse, collections::{BinaryHeap, HashMap}};

fn parse_pairs(file: &str) -> Vec<(usize, usize)> {
    file
        .lines()
        .map(|line| line.trim().split_once(' ').expect("Each line is expected to include two tokens"))
        .map(|(left, right)| (left.trim().parse().unwrap(), right.trim().parse().unwrap()))
        .collect()
}

fn part_one(file: &str) -> usize {
    let pairs = parse_pairs(file);

    let mut left_queue: BinaryHeap<_> = pairs.iter().map(|(left, _)| Reverse(left)).collect();
    let mut right_queue: BinaryHeap<_> = pairs.iter().map(|(_, right)| Reverse(right)).collect();

    let mut total = 0;

    while let (Some(Reverse(left)), Some(Reverse(right))) = (left_queue.pop(), right_queue.pop()) {
        total += (*left as isize - *right as isize).unsigned_abs();
    }

    total
}

fn part_two(file: &str) -> usize {
    let pairs = parse_pairs(file);

    let mut occurrences: HashMap<usize, usize> = HashMap::new();

    for num in pairs.iter().map(|(_, right)| right) {
        let entry = occurrences.entry(*num).or_insert(0);
        *entry += 1;
    }

    let mut total = 0;

    for num in pairs.iter().map(|(left, _)| left) {
        let occurrence_count = occurrences.get(num).unwrap_or(&0);
        
        total += num * occurrence_count;  
    }

    total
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
        assert_eq!(part_one(input), 11);
    }

    #[test]
    fn test_part_two() {
        let input = include_str!("../resources/example");
        assert_eq!(part_two(input), 31);
    }
}
