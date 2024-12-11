use std::collections::HashMap;

type Stone = usize;
type Stones = Vec<Stone>;
type IndexedStones = HashMap<Stone, usize>;

fn parse_stones(puzzle: &str) -> Stones {
    puzzle
        .split_whitespace()
        .map(|stone| stone.parse().unwrap())
        .collect()
}

fn indexed_stones(stones: &Stones) -> IndexedStones {
    let mut indexed: IndexedStones = HashMap::new();

    for stone in stones {
        indexed
            .entry(*stone)
            .and_modify(|indexed_stone| *indexed_stone += 1)
            .or_insert(1);
    }

    indexed
}

fn split_stone(stone: usize) -> (usize, usize) {
    let thread = stone.to_string();

    let (left, right) = thread.split_at(thread.len() / 2);

    (left.parse().unwrap(), right.parse().unwrap())
}

fn blink_once(stone: usize) -> Stones {
    if stone == 0 {
        return vec![1];
    }

    if stone.to_string().len() % 2 == 0 {
        let (left, right) = split_stone(stone);
        return vec![left, right];
    }

    vec![stone * 2024]
}

fn blink_stones(stones: &IndexedStones, times: usize) -> usize {
    if times == 0 {
        return stones.iter().map(|(_, count)| count).sum();
    }

    let mut new_stones: IndexedStones = HashMap::new();

    for (stone, count) in stones.iter() {
        for (new_stone, new_count) in indexed_stones(&blink_once(*stone)) {
            new_stones
                .entry(new_stone)
                .and_modify(|stone_count| *stone_count += count * new_count)
                .or_insert(count * new_count);
        }
    }

    blink_stones(&new_stones, times - 1)
}

fn blink_puzzle(puzzle: &str, blinks: usize) -> usize {
    let stones = indexed_stones(&parse_stones(puzzle));

    blink_stones(&stones, blinks)
}

fn main() {
    let input = include_str!("../resources/input");

    println!("Part one answer: {:?}", blink_puzzle(input, 25));
    println!("Part two answer: {:?}", blink_puzzle(input, 75));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test() {
        let input = include_str!("../resources/example");
        assert_eq!(blink_puzzle(input, 6), 22);
        assert_eq!(blink_puzzle(input, 25), 55312);
    }
}
