use std::collections::HashSet;

#[derive(Debug, PartialEq, Eq, Hash)]
struct Point(isize, isize, isize);

impl Point {
    fn neighbours(&self) -> [Point; 6] {
        [
            Point(self.0 - 1, self.1, self.2),
            Point(self.0 + 1, self.1, self.2),
            Point(self.0, self.1 - 1, self.2),
            Point(self.0, self.1 + 1, self.2),
            Point(self.0, self.1, self.2 - 1),
            Point(self.0, self.1, self.2 + 1),
        ]
    }
}

fn parse_point(line: &str) -> Point {
    let mut coordinates = line.split(',').map(|nb| nb.parse().unwrap());

    Point(
        coordinates.next().unwrap(),
        coordinates.next().unwrap(),
        coordinates.next().unwrap(),
    )
}

fn part_one(file: &str) -> usize {
    let points: Vec<Point> = file.lines().map(parse_point).collect();
    let set: HashSet<Point> = file.lines().map(parse_point).collect();

    points
        .iter()
        .map(|point| {
            point
                .neighbours()
                .iter()
                .filter(|neighbour| !set.contains(neighbour))
                .count()
        })
        .sum()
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
        assert_eq!(part_one(input), 64);
    }

    #[test]
    fn test_part_two() {
        let input = include_str!("../resources/example");
        assert_eq!(part_two(input), 0);
    }
}
