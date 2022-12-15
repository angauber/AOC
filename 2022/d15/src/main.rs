use std::cmp::max;

// sensor is the center of a taxicab cirle, beacon is the relative position to the center of that
// cirle and is on it's edge

#[derive(Debug)]
struct Position(isize, isize);

impl Position {
    fn manhattna_distance(&self, other: &Position) -> usize {
        ((self.0 - other.0).abs() + (self.1 - other.1).abs())
            .try_into()
            .unwrap()
    }
}

#[derive(Debug)]
struct Sensor {
    center: Position,
    length: usize,
}

impl Sensor {
    fn new(center: Position, edge: Position) -> Self {
        let length = center.manhattna_distance(&edge);

        Sensor { center, length }
    }

    fn row_is_reachable(&self, row: isize) -> bool {
        let center_row = self.center.1;

        let sensor_row_range = (center_row - self.length as isize)..=(center_row + self.length as isize);

        sensor_row_range.contains(&row)
    }

    /*
    fn reachable_positions_on_row() -> Vec<Position> {
        // we need to generate all reacahble positions for that row
    }
    */
}

// x=n, y=m
fn parse_position(position: &str) -> Position {
    let (left, right) = position.split_once(", ").unwrap();

    Position(
        left.split_once('=').unwrap().1.parse().unwrap(),
        right.split_once('=').unwrap().1.parse().unwrap(),
    )
}

// Sensor at x=20, y=1: closest beacon is at x=15, y=3
fn parse_sensor(line: &str) -> Sensor {
    let (sensor, beacon) = line.split_once(':').unwrap();

    let sensor_position = parse_position(sensor.split_once(" at ").unwrap().1);
    let beacon_position = parse_position(beacon.split_once(" at ").unwrap().1);

    Sensor::new(sensor_position, beacon_position)
}

fn part_one(file: &str) -> usize {
    file.lines().map(parse_sensor).filter(|sensor| sensor.row_is_reachable(10)).inspect(|sensor| println!("sensor {:?} can reach row {}", sensor, 10)).count();

    // filter on sensors that can reach an certain row (y)
    // for each of those get the positions the sensor can reach on this row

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
        assert_eq!(part_one(input), 26);
    }

    #[test]
    fn test_part_two() {
        let input = include_str!("../resources/example");
        assert_eq!(part_two(input), 0);
    }
}
