#![feature(iter_advance_by)]

fn compute_new_index(index: usize, value: isize, length: usize) -> usize {
    let mut range = (0..length);

    range.advance_by(index).unwrap();

    if value > 0 {
        let mut pos_range = range.cycle();

        pos_range.advance_by(value as usize).unwrap();

        return pos_range.next().unwrap();
    }

    let mut neg_range = range.rev().cycle();

    neg_range.advance_by(value.abs() as usize).unwrap();

    neg_range.next().unwrap()
}

fn part_one(file: &str) -> usize {
    let numbers: Vec<(usize, isize)> = file.lines().map(|line| line.parse().unwrap()).enumerate().collect();
    let numbers_len = numbers.len();
    let mut shifted_numbers = numbers.clone();

    println!("numbers: {:?}", numbers.iter().map(|nb| nb.1).collect::<Vec<_>>());

    for (index, number) in numbers {
        // we need to shift the number by it's number
        
        // first find the number in in the shifted numbers
        let shifted_old_index = shifted_numbers.iter().position(|&(shifted_index, _)| shifted_index == index).unwrap();

        let shifted = shifted_numbers.remove(shifted_old_index);

        let shifted_new_index = compute_new_index(shifted_old_index, shifted.1, numbers_len);

        shifted_numbers.insert(shifted_new_index, shifted);

        println!("value: {}, old_index: {}, new_index: {}", shifted.1, shifted_old_index, shifted_new_index);

        println!("shifted_numbers: {:?}", shifted_numbers.iter().map(|nb| nb.1).collect::<Vec<_>>());
    }

    0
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
        assert_eq!(part_one(input), 0);
    }

    #[test]
    fn test_part_two() {
        let input = include_str!("../resources/example");
        assert_eq!(part_two(input), 0);
    }
}
