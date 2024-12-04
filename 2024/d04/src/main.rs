use std::collections::HashMap;

type Position = (isize, isize);
type Map = HashMap<Position, char>;

fn sum_positions(left: Position, right: Position) -> Position {
    ((left.0 + right.0), (left.1 + right.1))
}

fn parse_map(file: &str) -> Map {
    let mut map: Map = HashMap::new();

    for (row, line) in file.lines().enumerate() {
        for (col, character) in line.chars().enumerate() {
            map.insert((row as isize, col as isize), character);
        }
    }

    map
}

fn match_in_direction(map: &Map, needle: &str, position: Position, direction: Position) -> bool {
    if needle.is_empty() {
        return true;
    }

    let value = map.get(&position);
    let next_character = needle.chars().next().unwrap();

    match value {
        Some(character) if *character == next_character => match_in_direction(
            map,
            &needle[1..],
            sum_positions(position, direction),
            direction,
        ),
        _ => false,
    }
}

fn needles_at_pos(map: &Map, needle: &str, position: Position) -> usize {
    let directions = [
        (-1, -1),
        (-1, 0),
        (-1, 1),
        (0, -1),
        (0, 1),
        (1, -1),
        (1, 0),
        (1, 1),
    ];

    directions
        .iter()
        .filter(|direction| match_in_direction(map, needle, position, **direction))
        .count()
}

fn is_x_mas(map: &Map, position: Position) -> bool {
    let segments = [
        (
            sum_positions(position, (-1, -1)),
            sum_positions(position, (1, 1)),
        ),
        (
            sum_positions(position, (1, -1)),
            sum_positions(position, (-1, 1)),
        ),
    ];

    segments
        .iter()
        .filter_map(|(start, end)| match (map.get(&start), map.get(&end)) {
            (Some(start), Some(end)) => Some([start.to_string(), end.to_string()].join("")),
            _ => None,
        })
        .filter(|segment| segment == "MS" || segment == "SM")
        .count()
        == 2
}

fn part_one(file: &str) -> usize {
    let map = parse_map(file);
    let mut total = 0;

    for (row, line) in file.lines().enumerate() {
        for (col, _) in line.chars().enumerate() {
            total += needles_at_pos(&map, "XMAS", (row as isize, col as isize));
        }
    }

    total
}

fn part_two(file: &str) -> usize {
    let map = parse_map(file);
    let mut total = 0;

    for (row, line) in file.lines().enumerate() {
        for (col, character) in line.chars().enumerate() {
            if character == 'A' && is_x_mas(&map, (row as isize, col as isize)) {
                total += 1;
            }
        }
    }

    total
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
        assert_eq!(part_one(input), 18);
    }

    #[test]
    fn test_part_two() {
        let input = include_str!("../resources/example");
        assert_eq!(part_two(input), 9);
    }
}
