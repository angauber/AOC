type Stones = Vec<usize>;

fn parse_stones(puzzle: &str) -> Stones {
    puzzle.split_whitespace().map(|stone| stone.parse().unwrap()).collect()
}

fn split(stone: usize) -> (usize, usize) {
    let thread = stone.to_string();

    let (left, right) = thread.split_at(thread.len() / 2);

    (left.parse().unwrap(), right.parse().unwrap())
}

fn blink(stones: &mut Stones, times: usize) {
    println!("result len: {}", stones.len());
    println!("stones: {:?}", stones);

    if times == 0 {
        return;
    }

    for i in (0..stones.len()).rev() {
        let stone = stones[i];

        if stone == 0 {
            stones[i] = 1;
            continue;
        }

        // problematic part, this will add elements exponentially
        if stone.to_string().len() % 2 == 0 {
            let (left, right) = split(stone);
            stones[i] = left;
            stones.insert(i + 1, right);
            continue;
        }

        stones[i] = stone * 2024;
    }

    blink(stones, times - 1);
}

fn blink_puzzle(puzzle: &str, blinks: usize) -> usize {
    let mut stones = parse_stones(puzzle);

    blink(&mut stones, blinks);

    stones.len()
}


fn main() {
//    let input = include_str!("../resources/input");

    let mut stones = vec![0];

    blink(&mut stones, 10);
//   println!("Part one answer: {:?}", blink_puzzle(input, 25));
//    println!("Part two answer: {:?}", blink_puzzle(input, 75));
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
