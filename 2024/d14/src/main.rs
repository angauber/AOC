use std::{
    collections::{HashMap, HashSet},
    io::{stdout, Write},
};

type Vec2 = (isize, isize);

#[derive(Debug)]
struct Robot {
    position: Vec2,
    velocity: Vec2,
}

const DIRECTIONS: [Vec2; 8] = [
    (0, 1),
    (1, 0),
    (0, -1),
    (-1, 0),
    (-1, -1),
    (-1, 1),
    (1, -1),
    (1, 1),
];

fn add(left: Vec2, right: Vec2) -> Vec2 {
    (left.0 + right.0, left.1 + right.1)
}

fn parse_robots(puzzle: &str) -> Vec<Robot> {
    puzzle
        .lines()
        .map(|line| line.split_once(' ').unwrap())
        .map(|(p, v)| (p.split_once('=').unwrap().1, v.split_once('=').unwrap().1))
        .map(|(p, v)| (p.split_once(',').unwrap(), v.split_once(',').unwrap()))
        .map(|((px, py), (vx, vy))| Robot {
            position: (px.parse().unwrap(), py.parse().unwrap()),
            velocity: (vx.parse().unwrap(), vy.parse().unwrap()),
        })
        .collect()
}

fn robot_position(robot: &Robot, bounds: Vec2, seconds: isize) -> Vec2 {
    let (px, py) = robot.position;
    let (vx, vy) = robot.velocity;
    let (bx, by) = bounds;

    let mut x = (px + (vx * seconds)) % bx;
    let mut y = (py + (vy * seconds)) % by;

    if x < 0 {
        x += bx;
    }

    if y < 0 {
        y += by;
    }

    (x, y)
}

fn part_one(file: &str, bounds: Vec2) -> usize {
    let robots = parse_robots(file);
    let mut positions: HashMap<Vec2, usize> = HashMap::new();

    let (bx, by) = bounds;
    let (mx, my) = (bx / 2, by / 2);

    for robot in robots {
        let position = robot_position(&robot, bounds, 100);

        let (x, y) = position;

        if x == mx || y == my {
            continue;
        }

        positions
            .entry(robot_position(&robot, bounds, 100))
            .and_modify(|robots| *robots += 1)
            .or_insert(1);
    }

    let q1: usize = positions
        .iter()
        .filter(|((x, y), _)| *x < mx && *y < my)
        .map(|(_, count)| count)
        .sum();

    let q2: usize = positions
        .iter()
        .filter(|((x, y), _)| *x > mx && *y < my)
        .map(|(_, count)| count)
        .sum();

    let q3: usize = positions
        .iter()
        .filter(|((x, y), _)| *x < mx && *y > my)
        .map(|(_, count)| count)
        .sum();

    let q4: usize = positions
        .iter()
        .filter(|((x, y), _)| *x > mx && *y > my)
        .map(|(_, count)| count)
        .sum();

    q1 * q2 * q3 * q4
}

#[allow(unused_must_use)]
fn print_xmas_tree(robots: HashSet<Vec2>, bounds: Vec2) {
    let (bx, by) = bounds;

    for y in 0..bx {
        for x in 0..by {
            let c = match robots.contains(&(x, y)) {
                true => '*',
                false => ' ',
            };
            print!("{}", c);
            stdout().flush();
        }
        println!();
        stdout().flush();
    }
}

fn part_two(file: &str, bounds: Vec2) -> usize {
    let robots = parse_robots(file);
    let mut iter: usize = 0;

    loop {
        let mut positions: HashSet<Vec2> = HashSet::new();

        for robot in &robots {
            positions.insert(robot_position(robot, bounds, iter as isize));
        }

        for robot_pos in &positions {
            let neighbours = DIRECTIONS
                .iter()
                .map(|direction| add(*robot_pos, *direction))
                .filter(|neighbour| positions.contains(neighbour))
                .count();

            // there is a robot that is packed with neighbours
            // surely they must be representing something
            if neighbours == 8 {
                print_xmas_tree(positions, bounds);
                return iter;
            }
        }

        iter += 1;
    }
}

fn main() {
    let input = include_str!("../resources/input");

    println!("Part one answer: {:?}", part_one(input, (101, 103)));
    println!("Part two answer: {:?}", part_two(input, (101, 103)));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let input = include_str!("../resources/example");
        assert_eq!(part_one(input, (11, 7)), 12);
    }
}
