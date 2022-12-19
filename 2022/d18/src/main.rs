use std::thread;
use std::{collections::HashSet, ops::RangeInclusive};

#[derive(Debug, PartialEq, Eq, Hash, Clone)]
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

fn flood_fill(
    current: Point,
    lava: &HashSet<Point>,
    flooded: &mut HashSet<Point>,
    dx: &RangeInclusive<isize>,
    dy: &RangeInclusive<isize>,
    dz: &RangeInclusive<isize>,
) -> usize {
    // OOB or already flooded
    if !dx.contains(&current.0)
        || !dy.contains(&current.1)
        || !dz.contains(&current.2)
        || flooded.contains(&current)
    {
        return 0;
    }

    flooded.insert(current.clone());

    current
        .neighbours()
        .into_iter()
        .map(|neighbour| match lava.contains(&neighbour) {
            true => 1,
            false => flood_fill(neighbour, lava, flooded, dx, dy, dz),
        })
        .sum()
}

fn part_two(file: &str) -> usize {
    let points: Vec<Point> = file.lines().map(parse_point).collect();
    let lava: HashSet<Point> = file.lines().map(parse_point).collect();
    let mut flooded: HashSet<Point> = HashSet::new();

    let dx = points.iter().map(|p| p.0).min().unwrap() - 2
        ..=points.iter().map(|p| p.0).max().unwrap() + 2;
    let dy = points.iter().map(|p| p.1).min().unwrap() - 2
        ..=points.iter().map(|p| p.1).max().unwrap() + 2;
    let dz = points.iter().map(|p| p.2).min().unwrap() - 2
        ..=points.iter().map(|p| p.2).max().unwrap() + 2;

    let start = Point(*dx.start(), *dy.start(), *dz.start());

    thread::Builder::new()
        .stack_size(900_000 * 0xFF)
        .spawn(move || flood_fill(start, &lava, &mut flooded, &dx, &dy, &dz))
        .unwrap()
        .join()
        .unwrap()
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
        assert_eq!(part_two(input), 58);
    }
}
