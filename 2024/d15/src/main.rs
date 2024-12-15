#![feature(if_let_guard)]

use std::collections::{HashMap, LinkedList};
use std::io::Write;
use std::{collections::HashSet, io::stdout};

type Vec2 = (isize, isize);
type Walls = HashSet<Vec2>;
type Boxes = HashMap<Vec2, char>;
type Moves = LinkedList<char>;

fn add(left: Vec2, right: Vec2) -> Vec2 {
    (left.0 + right.0, left.1 + right.1)
}

fn parse_puzzle(puzzle: &str, wide: bool) -> (Walls, Boxes, Vec2, Moves) {
    let (map, moves_sequence) = puzzle.split_once("\n\n").unwrap();

    let mut walls: Walls = HashSet::new();
    let mut boxes: Boxes = HashMap::new();
    let mut robot: Option<Vec2> = None;
    let moves: Moves = moves_sequence.chars().filter(|c| *c != '\n').collect();

    let entities = map.lines().enumerate().flat_map(|(row, line)| {
        line.chars()
            .enumerate()
            .map(move |(col, entity)| ((row as isize, col as isize), entity))
    });

    for (position, entity) in entities {
        let (x, y) = match wide {
            true => (position.0, position.1 * 2),
            false => position,
        };

        match entity {
            '@' => {
                robot = Some((x, y));
            }
            '#' => {
                walls.insert((x, y));

                if wide {
                    walls.insert((x, y + 1));
                }
            }
            'O' => match wide {
                true => {
                    boxes.insert((x, y), '[');
                    boxes.insert((x, y + 1), ']');
                }
                false => {
                    boxes.insert((x, y), 'O');
                }
            },
            _ => {}
        }
    }

    (walls, boxes, robot.unwrap(), moves)
}

#[allow(unused_must_use)]
fn print_map(walls: &Walls, boxes: &Boxes, robot: &Vec2) {
    let bx = *walls.iter().map(|(x, _)| x).max().unwrap();
    let by = *walls.iter().map(|(_, y)| y).max().unwrap();

    for x in 0..bx + 1 {
        for y in 0..by + 1 {
            let c = match (x, y) {
                w if walls.contains(&w) => '#',
                b if let Some(c) = boxes.get(&b) => *c,
                r if robot == &r => '@',
                _ => '.',
            };
            print!("{}", c);
            stdout().flush();
        }
        println!();
        stdout().flush();
    }
    println!();
}

fn traverse_boxes(from: Vec2, direction: Vec2, walls: &Walls, boxes: &Boxes) -> Option<Vec2> {
    if walls.contains(&from) {
        return None;
    }

    if boxes.get(&from).is_none() {
        return Some(from);
    }

    traverse_boxes(add(from, direction), direction, walls, boxes)
}

fn traverse_wide_boxes(
    spot: Vec2,
    direction: Vec2,
    walls: &Walls,
    boxes: &Boxes,
    traversed: &mut Boxes,
) -> Option<Boxes> {
    if walls.contains(&spot) {
        return None;
    }

    let spot_box = boxes.get(&spot).map(|c| match c {
        '[' => (spot, add(spot, (0, 1))),
        ']' => (add(spot, (0, -1)), spot),
        _ => panic!("unknown box"),
    });

    let Some((left, right)) = spot_box else {
        return Some(traversed.clone());
    };

    traversed.insert(left, '[');
    traversed.insert(right, ']');

    let (dx, dy) = direction;

    let next_spots = match dx {
        x if x != 0 => vec![add(left, direction), add(right, direction)],
        _ => match dy {
            y if y < 0 => vec![add(left, direction)],
            y if y > 0 => vec![add(right, direction)],
            _ => panic!("invalid move"),
        },
    };

    let traversed: Vec<Option<Boxes>> = next_spots
        .iter()
        .map(|next_spot| traverse_wide_boxes(*next_spot, direction, walls, boxes, traversed))
        .collect();

    if traversed.iter().any(|boxes| boxes.is_none()) {
        return None;
    }

    let mut merged = HashMap::new();

    for wide_boxes in traversed.iter().filter_map(|bxs| bxs.clone()) {
        for (wide_spot, c) in wide_boxes {
            merged.entry(wide_spot).or_insert(c);
        }
    }

    Some(merged)
}

fn move_robot(walls: &Walls, boxes: &mut Boxes, robot: &mut Vec2, robot_move: char, wide: bool) {
    let direction = match robot_move {
        '^' => (-1, 0),
        '>' => (0, 1),
        'v' => (1, 0),
        '<' => (0, -1),
        _ => panic!("unknown move"),
    };

    let next_spot = add(*robot, direction);

    // robot is running into a wall
    if walls.contains(&next_spot) {
        return;
    }

    let Some(next_box) = boxes.get(&next_spot) else {
        // robot as a free spot
        robot.0 = next_spot.0;
        robot.1 = next_spot.1;
        return;
    };

    if !wide {
        // the robot has a box in front of him, find the first free spot
        if let Some(next_free_spot) = traverse_boxes(next_spot, direction, walls, boxes) {
            // swap boxes
            boxes.remove(&next_spot);
            boxes.insert(next_free_spot, 'O');

            robot.0 = next_spot.0;
            robot.1 = next_spot.1;
        }
        return;
    }

    if let Some(wide_boxes) =
        traverse_wide_boxes(next_spot, direction, walls, boxes, &mut HashMap::new())
    {
        // shift all wide boxes
        println!("traversed {} boxes", wide_boxes.len());

        for wb in wide_boxes.keys() {
            boxes.remove(wb);
        }

        for (wb, c) in wide_boxes {
            boxes.insert(add(wb, direction), c);
        }

        robot.0 = next_spot.0;
        robot.1 = next_spot.1;
    }
}

fn part_one(file: &str) -> usize {
    let (walls, mut boxes, mut robot, mut moves) = parse_puzzle(file, false);

    while let Some(robot_move) = moves.pop_front() {
        move_robot(&walls, &mut boxes, &mut robot, robot_move, false);
    }

    print_map(&walls, &boxes, &robot);

    boxes.keys().map(|(x, y)| (100 * *x + *y) as usize).sum()
}

fn part_two(file: &str) -> usize {
    let (walls, mut boxes, mut robot, mut moves) = parse_puzzle(file, true);

    while let Some(robot_move) = moves.pop_front() {
        move_robot(&walls, &mut boxes, &mut robot, robot_move, true);
    }

    print_map(&walls, &boxes, &robot);

    boxes
        .iter()
        .filter(|(_, v)| **v == '[')
        .map(|(k, _)| k)
        .map(|(x, y)| (100 * *x + *y) as usize)
        .sum()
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
        assert_eq!(part_one(include_str!("../resources/example")), 10092);
    }

    #[test]
    fn test_part_two() {
        assert_eq!(part_two(include_str!("../resources/example")), 9021);
    }
}
