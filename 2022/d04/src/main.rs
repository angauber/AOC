use std::ops::RangeInclusive;

type Range = RangeInclusive<usize>;

fn assignment_range(assignment: &str) -> Range {
    let (start, end) = assignment.split_once('-').unwrap();

    start.parse::<usize>().unwrap()..=end.parse::<usize>().unwrap()
}

fn range_is_contained(first_assignment: &Range, second_assignment: &Range) -> bool {
    first_assignment.contains(&second_assignment.start())
        && first_assignment.contains(&second_assignment.end())
}

fn range_overlaps(first_assignment: &Range, second_assignment: &Range) -> bool {
    first_assignment.contains(&second_assignment.start())
        || first_assignment.contains(&second_assignment.end())
}

fn part_one(file: &str) -> usize {
    file.lines()
        .map(|line| line.split_once(',').unwrap())
        .map(|(a, b)| (assignment_range(a), assignment_range(b)))
        .filter(|(a, b)| range_is_contained(a, b) || range_is_contained(b, a))
        .count()
}

fn part_two(file: &str) -> usize {
    file.lines()
        .map(|line| line.split_once(',').unwrap())
        .map(|(a, b)| (assignment_range(a), assignment_range(b)))
        .filter(|(a, b)| range_overlaps(a, b) || range_overlaps(b, a))
        .count()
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
        assert_eq!(part_one(&input), 2);
    }

    #[test]
    fn test_part_two() {
        let input = include_str!("../resources/example");
        assert_eq!(part_two(&input), 4);
    }
}
