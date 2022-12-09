use strum::IntoEnumIterator;
use strum_macros::EnumIter;

type TreeMap = Vec<Vec<usize>>;

#[derive(EnumIter)]
enum CardinalDirection {
    North,
    East,
    South,
    West,
}

struct TreePosition {
    row: i32,
    col: i32,
}

impl TreePosition {
    pub fn new(row: i32, col: i32) -> Self {
        TreePosition { row, col }
    }

    pub fn next(&self, direction: &CardinalDirection) -> Self {
        match direction {
            CardinalDirection::North => TreePosition::new(self.row - 1, self.col),
            CardinalDirection::East => TreePosition::new(self.row, self.col + 1),
            CardinalDirection::South => TreePosition::new(self.row + 1, self.col),
            CardinalDirection::West => TreePosition::new(self.row, self.col - 1),
        }
    }
}

fn get_tree(map: &TreeMap, index: &TreePosition) -> Option<usize> {
    let row: Result<usize, _> = index.row.try_into();
    let col: Result<usize, _> = index.col.try_into();

    match (row, col) {
        (Ok(row), Ok(col)) => match map.get(row) {
            Some(trees) => trees.get(col).copied(),
            None => None,
        },
        _ => None,
    }
}

fn tree_is_visible_in_direction(
    map: &TreeMap,
    threshold: usize,
    index: TreePosition,
    direction: CardinalDirection,
) -> bool {
    match get_tree(map, &index) {
        None => true,
        Some(n) if n >= threshold => false,
        Some(_) => tree_is_visible_in_direction(map, threshold, index.next(&direction), direction),
    }
}

fn tree_scenic_score_in_direction(
    map: &TreeMap,
    threshold: usize,
    scenic_score: usize,
    index: TreePosition,
    direction: CardinalDirection,
) -> usize {
    match get_tree(map, &index) {
        None => scenic_score,
        Some(n) if n >= threshold => scenic_score + 1,
        Some(_) => tree_scenic_score_in_direction(
            map,
            threshold,
            scenic_score + 1,
            index.next(&direction),
            direction,
        ),
    }
}

fn tree_is_visible(map: &TreeMap, threshold: usize, index: TreePosition) -> bool {
    CardinalDirection::iter().any(|direction| {
        tree_is_visible_in_direction(map, threshold, index.next(&direction), direction)
    })
}

fn tree_scenic_score(map: &TreeMap, threshold: usize, index: TreePosition) -> usize {
    CardinalDirection::iter()
        .map(|direction| {
            tree_scenic_score_in_direction(map, threshold, 0, index.next(&direction), direction)
        })
        .product()
}

fn build_tree_map(file: &str) -> TreeMap {
    file.lines()
        .map(|line| {
            line.chars()
                .map(|tree| tree.to_digit(10).unwrap().try_into().unwrap())
                .collect()
        })
        .collect()
}

fn part_one(file: &str) -> usize {
    let trees = build_tree_map(file);

    trees
        .iter()
        .enumerate()
        .map(|(tree_row, row_trees)| {
            row_trees
                .iter()
                .enumerate()
                .filter(|&(tree_col, &tree_height)| {
                    tree_is_visible(
                        &trees,
                        tree_height,
                        TreePosition::new(
                            tree_row.try_into().unwrap(),
                            tree_col.try_into().unwrap(),
                        ),
                    )
                })
                .count()
        })
        .sum()
}

fn part_two(file: &str) -> usize {
    let trees = build_tree_map(file);

    trees
        .iter()
        .enumerate()
        .flat_map(|(tree_row, row_trees)| {
            row_trees
                .iter()
                .enumerate()
                .map(|(tree_col, &tree_height)| {
                    tree_scenic_score(
                        &trees,
                        tree_height,
                        TreePosition::new(
                            tree_row.try_into().unwrap(),
                            tree_col.try_into().unwrap(),
                        ),
                    )
                })
                .collect::<Vec<_>>()
        })
        .max()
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
        assert_eq!(part_one(&input), 21);
    }

    #[test]
    fn test_part_two() {
        let input = include_str!("../resources/example");
        assert_eq!(part_two(&input), 8);
    }
}
