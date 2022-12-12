use std::collections::HashMap;

type HeightMap = Vec<Vec<usize>>;
type Position = (usize, usize);

fn get_height(c: char) -> usize {
    match c {
        'S' => get_height('a'),
        'E' => get_height('z'),
        letter => ('a'..='z')
            .enumerate()
            .find_map(|(index, character)| (character == letter).then_some(index))
            .unwrap(),
    }
}

fn parse_height_map(file: &str) -> HeightMap {
    file.lines()
        .map(|line| line.chars().map(get_height).collect())
        .collect()
}

fn parse_positions(file: &str, character: char) -> Vec<Position> {
    file.lines()
        .enumerate()
        .filter_map(|(row, line)| {
            line.chars().enumerate().find_map(|(col, other_character)| {
                (other_character == character).then_some((row, col))
            })
        })
        .collect()
}

fn reachable_neighbour(
    map: &HeightMap,
    current_height: usize,
    neighbour: (isize, isize),
) -> Option<Position> {
    let neighbour_row: Option<usize> = neighbour.0.try_into().ok();
    let neighbour_col: Option<usize> = neighbour.1.try_into().ok();

    match (neighbour_row, neighbour_col) {
        (Some(row), Some(col)) => match map.get(row) {
            Some(line) => match line.get(col) {
                Some(height) if *height == 0 || current_height >= *height - 1 => Some((row, col)),
                _ => None,
            },
            None => None,
        },
        _ => None,
    }
}

fn reachable_neighbours(map: &HeightMap, (row, col): Position) -> Vec<Position> {
    let current_height = map[row][col];

    let shifts = [(-1, 0), (1, 0), (0, -1), (0, 1)];

    shifts
        .iter()
        .filter_map(|(row_shift, col_shift)| {
            reachable_neighbour(
                map,
                current_height,
                (row as isize + row_shift, col as isize + col_shift),
            )
        })
        .collect()
}

fn shortest_path_len(height_map: &HeightMap, start: Position, end: Position) -> Option<usize> {
    let mut to_visit: Vec<(Position, usize)> = Vec::new();
    let mut distances: HashMap<Position, usize> = HashMap::new();

    to_visit.push((start, 0));
    distances.insert(start, 0);

    while let Some((node, node_distance)) = to_visit.pop() {
        for neighbour in reachable_neighbours(height_map, node) {
            let new_distance = node_distance + 1;

            let is_shorter = distances
                .get(&neighbour)
                .map_or(true, |&old| new_distance < old);

            if is_shorter {
                distances.insert(neighbour, new_distance);
                to_visit.push((neighbour, new_distance));
            }
        }
    }

    distances.get(&end).copied()
}

fn part_one(file: &str) -> usize {
    let height_map = parse_height_map(file);
    let start = parse_positions(file, 'S')[0];
    let end = parse_positions(file, 'E')[0];

    shortest_path_len(&height_map, start, end).unwrap()
}

fn part_two(file: &str) -> usize {
    let height_map = parse_height_map(file);
    let end = parse_positions(file, 'E')[0];
    let mut starts = parse_positions(file, 'a');

    starts.push(parse_positions(file, 'S')[0]);

    starts
        .into_iter()
        .map(|start| shortest_path_len(&height_map, start, end).unwrap())
        .min()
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
        assert_eq!(part_one(&input), 31);
    }

    #[test]
    fn test_part_two() {
        let input = include_str!("../resources/example");
        assert_eq!(part_two(&input), 29);
    }
}
