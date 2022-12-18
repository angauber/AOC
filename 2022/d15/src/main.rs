use std::{cmp::max, collections::HashSet, ops::RangeInclusive};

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
    closest_beacon: Position,
}

impl Sensor {
    fn new(center: Position, closest_beacon: Position) -> Self {
        let length = center.manhattna_distance(&closest_beacon);

        Sensor {
            center,
            closest_beacon,
            length,
        }
    }

    fn coverage_on_row(&self, row: isize) -> Option<RangeInclusive<isize>> {
        let Position(center_col, center_row) = self.center;

        let sensor_rows = (center_row - self.length as isize)..=(center_row + self.length as isize);

        if !sensor_rows.contains(&row) {
            return None;
        }

        let center_delta = (center_row - row).abs();

        let range_half_length = self.length - center_delta as usize;

        let range_start = center_col - range_half_length as isize;
        let range_end = center_col + range_half_length as isize;

        Some(range_start..=range_end)
    }
}

fn merge_ranges(ranges: Vec<RangeInclusive<isize>>) -> Vec<RangeInclusive<isize>> {
    let mut merged = vec![ranges[0].clone()];

    for range in ranges {
        let last = merged.last_mut().unwrap();

        if last.contains(range.start()) || *last.end() + 1 == *range.start() {
            if !last.contains(range.end()) {
                *last = *last.start()..=*range.end();
            }
        } else {
            merged.push(range);
        }
    }

    merged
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

fn part_one(file: &str, row: isize) -> usize {
    let sensors: Vec<Sensor> = file.lines().map(parse_sensor).collect();

    let mut ranges: Vec<RangeInclusive<isize>> = sensors
        .iter()
        .filter_map(|sensor| sensor.coverage_on_row(row))
        .collect();

    ranges.sort_by(|a, b| a.start().cmp(b.start()));

    let merged_ranges = merge_ranges(ranges);

    let beacons_on_row: HashSet<isize> = sensors
        .iter()
        .filter_map(|sensor| (sensor.closest_beacon.1 == row).then_some(sensor.closest_beacon.0))
        .collect();

    merged_ranges
        .iter()
        .map(|range| {
            let mut range_length = (range.end() - range.start()) as usize;

            if range.contains(&0) {
                range_length += 1;
            }

            for beacon in beacons_on_row.iter() {
                if range.contains(beacon) {
                    range_length -= 1;
                }
            }

            range_length
        })
        .sum()
}

fn part_two(file: &str, upper_bound: usize) -> usize {
    let sensors: Vec<Sensor> = file.lines().map(parse_sensor).collect();

    let distress_beacoon_position = (0..=upper_bound)
        .find_map(|row| {
            let mut ranges: Vec<RangeInclusive<isize>> = sensors
                .iter()
                .filter_map(|sensor| sensor.coverage_on_row(row as isize))
                .collect();

            ranges.sort_by(|a, b| a.start().cmp(b.start()));

            let merged_ranges = merge_ranges(ranges);

            match merged_ranges.len() {
                2 => Some(Position(
                    *merged_ranges.first().unwrap().end() + 1,
                    row as isize,
                )),
                _ => None,
            }
        })
        .unwrap();

    (distress_beacoon_position.0 * 4000000 + distress_beacoon_position.1) as usize
}

fn main() {
    let input = include_str!("../resources/input");

    println!("Part one answer: {:?}", part_one(input, 2000000));
    println!("Part two answer: {:?}", part_two(input, 4000000));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let input = include_str!("../resources/example");
        assert_eq!(part_one(input, 10), 26);
    }

    #[test]
    fn test_part_two() {
        let input = include_str!("../resources/example");
        assert_eq!(part_two(input, 20), 56000011);
    }
}
