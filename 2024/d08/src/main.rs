use std::{
    cmp::Ordering,
    collections::{HashMap, HashSet},
};

type Vec2 = (isize, isize);

fn parse_puzzle(puzzle: &str) -> (Vec2, HashMap<char, Vec<Vec2>>) {
    let rows = puzzle.lines().count() as isize;
    let cols = puzzle.lines().next().unwrap().len() as isize;
    let bounds = (rows, cols);
    let mut antenas = HashMap::new();

    let iterable_puzzle = puzzle
        .lines()
        .enumerate()
        .flat_map(|(row, line)| {
            line.chars()
                .enumerate()
                .map(move |(col, antena)| ((row as isize, col as isize), antena))
        })
        .filter(|(_, antena)| *antena != '.');

    for (position, antena) in iterable_puzzle {
        antenas
            .entry(antena)
            .and_modify(|positions: &mut Vec<Vec2>| positions.push(position))
            .or_insert(Vec::from([position]));
    }

    (bounds, antenas)
}

fn compute_antinode(antena_a: Vec2, antena_b: Vec2, bounds: Vec2) -> Option<Vec2> {
    let (ax, ay) = antena_a;
    let (bx, by) = antena_b;
    let (dx, dy) = ((ax - bx).abs(), (ay - by).abs());

    let antinode_x = match ax.cmp(&bx) {
        Ordering::Equal => ax,
        Ordering::Less => ax - dx,
        Ordering::Greater => ax + dx,
    };

    let antinode_y = match ay.cmp(&by) {
        Ordering::Equal => ay,
        Ordering::Less => ay - dy,
        Ordering::Greater => ay + dy,
    };

    if antinode_x < 0 || antinode_x >= bounds.0 || antinode_y < 0 || antinode_y >= bounds.1 {
        return None;
    }

    Some((antinode_x, antinode_y))
}

fn compute_resonant_antinodes(antena_a: Vec2, antena_b: Vec2, bounds: Vec2) -> Vec<Vec2> {
    let mut antinodes = Vec::new();
    let mut previous_antinode = antena_b;
    let mut next_antinode = Some(antena_a);

    while let Some(antinode) = next_antinode {
        antinodes.push(antinode);
        next_antinode = compute_antinode(antinode, previous_antinode, bounds);
        previous_antinode = antinode;
    }

    antinodes
}

fn part_one(file: &str) -> usize {
    let (bounds, antenas) = parse_puzzle(file);
    let mut antinodes: HashSet<Vec2> = HashSet::new();

    for (_, positions) in antenas.iter() {
        for (index_a, antena_a) in positions.iter().enumerate() {
            for (index_b, antena_b) in positions.iter().enumerate() {
                if index_b <= index_a {
                    continue;
                }

                let antinodes_couple = [
                    compute_antinode(*antena_a, *antena_b, bounds),
                    compute_antinode(*antena_b, *antena_a, bounds),
                ];

                for antinode in antinodes_couple.iter().filter_map(|a| *a) {
                    antinodes.insert(antinode);
                }
            }
        }
    }

    antinodes.len()
}

fn part_two(file: &str) -> usize {
    let (bounds, antenas) = parse_puzzle(file);
    let mut antinodes: HashSet<Vec2> = HashSet::new();

    for (_, positions) in antenas.iter() {
        for (index_a, antena_a) in positions.iter().enumerate() {
            for (index_b, antena_b) in positions.iter().enumerate() {
                if index_b <= index_a {
                    continue;
                }

                let antinodes_a = compute_resonant_antinodes(*antena_a, *antena_b, bounds);
                let antinodes_b = compute_resonant_antinodes(*antena_b, *antena_a, bounds);

                let couple_antinodes: Vec<Vec2> = antinodes_a
                    .into_iter()
                    .chain(antinodes_b.into_iter())
                    .collect();

                for antinode in couple_antinodes {
                    antinodes.insert(antinode);
                }
            }
        }
    }

    antinodes.len()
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
        assert_eq!(part_one(include_str!("../resources/example_basic")), 2);
        assert_eq!(part_one(include_str!("../resources/example_triple")), 4);
        assert_eq!(part_one(include_str!("../resources/example_diff")), 4);
        assert_eq!(part_one(include_str!("../resources/example")), 14);
    }

    #[test]
    fn test_part_two() {
        assert_eq!(part_two(include_str!("../resources/example_resonance")), 9);
        assert_eq!(part_two(include_str!("../resources/example")), 34);
    }
}
