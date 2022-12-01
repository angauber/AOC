#![feature(binary_heap_into_iter_sorted)]

use std::{fs, collections::BinaryHeap};

macro_rules! read_input {
    ($path:expr) => {{
        fs::read_to_string($path).expect("Something went wrong while reading the file")
    }};
}

fn part_one(file: &str) -> usize {
    let elves_total_calories: BinaryHeap<usize> = file
        .trim()
        .split("\n\n")
        .map(|elve_food_items|
            elve_food_items
            .trim()
            .split("\n")
            .map(|elve_food_item: &str| elve_food_item.parse::<usize>().unwrap())
            .reduce(|total: usize, current: usize| total + current)
            .unwrap()
        )
        .collect();

    *elves_total_calories.peek().unwrap()
}

fn part_two(file: &str) -> usize {
    let elves_total_calories: BinaryHeap<usize> = file
        .trim()
        .split("\n\n")
        .map(|elve_food_items|
            elve_food_items
            .trim()
            .split("\n")
            .map(|elve_food_item: &str| elve_food_item.parse::<usize>().unwrap())
            .reduce(|total: usize, current: usize| total + current)
            .unwrap()

        )
        .collect();

    elves_total_calories.into_iter_sorted().take(3).sum()
}

fn main() {
    let input = read_input!("./resources/input");

    println!("Part one answer: {:?}", part_one(&input));
    println!("Part two answer: {:?}", part_two(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let input = read_input!("./resources/example");
        assert_eq!(part_one(&input), 24000);
    }

    #[test]
    fn test_part_two() {
        let input = read_input!("./resources/example");
        assert_eq!(part_two(&input), 45000);
    }
}
