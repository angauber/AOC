#![feature(iter_map_windows)]

use std::collections::HashMap;

const WAYPOINTS: usize = 6;

use std::cmp::Ordering;

fn waypoints(file: &str) -> Vec<usize> {
    let mut waypoints: Vec<_> = file
        .trim()
        .chars()
        .map(|c| match c {
            'r' => 0,
            'o' => 1,
            'y' => 2,
            'g' => 3,
            'b' => 4,
            'v' => 5,
            _ => panic!("unexpected char"),
        })
        .collect();

    waypoints.insert(0, 0);

    waypoints
}

fn waypoints_distance(a: usize, b: usize) -> usize {
    match a.cmp(&b) {
        Ordering::Equal => WAYPOINTS,
        Ordering::Less => b - a,
        Ordering::Greater => WAYPOINTS - a + b,
    }
}

fn waypoints_map(file: &str) -> HashMap<usize, usize> {
    waypoints(file)
        .iter()
        .fold(HashMap::new(), |mut stash, &container| {
            *stash.entry(container).or_insert(0) += 1;
            stash
        })
        .into_iter()
        .collect()
}

fn part_one(file: &str) -> usize {
    waypoints(file)
        .into_iter()
        .map_windows(|[a, b]| waypoints_distance(*a, *b))
        .sum()
}

fn part_two(file: &str) -> usize {
    let mut waypoints = waypoints_map(file);
    let mut current = 0;
    let mut reorganized = vec![];

    while !waypoints.is_empty() {
        let (next, count) = waypoints
            .clone()
            .into_iter()
            .max_by_key(|waypoint| waypoints_distance(current, waypoint.0))
            .unwrap();

        for _n in 0..count {
            reorganized.push(next);
        }

        waypoints.remove(&next);
        current = next;
    }

    reorganized
        .into_iter()
        .map_windows(|[a, b]| waypoints_distance(*a, *b))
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
        assert_eq!(part_one("roygbv"), 11);
        assert_eq!(part_one("vbgyor"), 30);
        assert_eq!(part_one("vvvvvv"), 35);
    }

    #[test]
    fn test_part_two() {
        assert_eq!(part_two("vrvbvg"), 33);
        assert_eq!(part_two("groovyyoyo"), 55);
        assert_eq!(part_two("roygbvroygbvroygbv"), 103);
    }
}
