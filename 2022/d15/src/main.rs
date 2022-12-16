use std::{cmp::max, ops::RangeInclusive};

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

    fn reachable_cols_on_row(&self, row: isize) -> Option<RangeInclusive<isize>> {
        let Position(center_row, center_col) = self.center;

        let sensor_rows = (center_row - self.length as isize)..=(center_row + self.length as isize);

        if !sensor_rows.contains(&row) {
            return None;
        }

       let center_delta = (center_row - row).abs();

       let range_half_length = self.length - center_delta as usize;

       let range_start = center_col - range_half_length as isize;
       let range_end = center_col + range_half_length as isize;


       println!("sensor: {:?}, range: {}..={}", self, range_start, range_end);

       Some(range_start..=range_end)
    }
}

fn parse_position(position: &str) -> Position {
    let (left, right) = position.split_once(", ").unwrap();

    Position(
        left.split_once('=').unwrap().1.parse().unwrap(),
        right.split_once('=').unwrap().1.parse().unwrap(),
    )
}

fn parse_sensor(line: &str) -> Sensor {
    let (sensor, beacon) = line.split_once(':').unwrap();

    let sensor_position = parse_position(sensor.split_once(" at ").unwrap().1);
    let beacon_position = parse_position(beacon.split_once(" at ").unwrap().1);

    Sensor::new(sensor_position, beacon_position)
}

fn part_one(file: &str) -> usize {
    let ranges: Vec<RangeInclusive<isize>> = file
        .lines()
        .map(parse_sensor)
        .filter_map(|sensor| sensor.reachable_cols_on_row(10))
        .collect();

    ranges.sort();

    println!("ranges: {:#?}", ranges);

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
