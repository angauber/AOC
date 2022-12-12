use std::collections::{HashSet, HashMap};

type HeightMap = Vec<Vec<usize>>;
type Position = (usize, usize);

fn get_height(c: char) -> usize {
    match c {
        'S' => get_height('a'),
        'E' => get_height('z'),
        letter => ('a'..='z').enumerate().find_map(|(index, character)| (character == letter).then_some(index)).unwrap(),
    }
}

fn parse_height_map(file: &str) -> HeightMap {
    file.lines().map(|line| line.chars().map(get_height).collect()).collect()
}

fn parse_position(file: &str, character: char) -> Position {
    file.lines().enumerate().find_map(|(row, line)| line.chars().enumerate().find_map(|(col, other_character)| (other_character == character).then_some((row, col)))).unwrap()
}

fn reachable_neighbour(map: &HeightMap, current_height: usize, neighbour: (isize, isize)) -> Option<Position> {
    let neighbour_row: Option<usize> = neighbour.0.try_into().ok();
    let neighbour_col: Option<usize> = neighbour.1.try_into().ok();

    match (neighbour_row, neighbour_col) {
        (Some(row), Some(col)) => match map.get(row) {
            Some(line) => match line.get(col) {
                Some(height) if current_height >= (height - 1) => Some((row, col)),
                _ => None,
            },
            None => None,
        },
        _ => None,
    }
}

fn reachable_neighbours(map: &HeightMap, (row, col): Position) -> Vec<Position> {
    let current_height = map[row][col];

    let shifts = [
        (-1, 0),
        (1, 0),
        (0, -1),
        (0, 1),
    ];

    shifts
        .iter()
        .filter_map(|(row_shift, col_shift)| reachable_neighbour(map, current_height, (row as isize + row_shift, col as isize + col_shift)))
        .collect()
}

fn part_one(file: &str) -> usize {
    let height_map = parse_height_map(file);
    let start = parse_position(file, 'S');
    let end = parse_position(file, 'E');

    let mut unvisited: HashSet<Position> = HashSet::new();
    let mut distance: HashMap<Position, usize> = HashMap::new();

    for (row, lines) in height_map.iter().enumerate() {
        for (col, _) in lines.iter().enumerate() {
            unvisited.insert((row, col));
        }
    }

   distance.insert(start, 0);

    0
}

fn part_two(file: &str) -> usize {
    0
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
        assert_eq!(part_one(&input), 0);
    }

    #[test]
    fn test_part_two() {
        let input = include_str!("../resources/example");
        assert_eq!(part_two(&input), 0);
    }
}
