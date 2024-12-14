use std::collections::HashSet;

type Vec2 = (isize, isize);
type Button = Vec2;
type Prize = Vec2;
type Machine = (Button, Button, Prize);

fn parse_machine(machine: &str) -> Machine {
    let numbers = machine
        .lines()
        .map(|line| line.split_once(": ").unwrap().1)
        .map(|numbers| numbers.split_once(", ").unwrap())
        .map(|(x, y)| (x[2..].parse().unwrap(), y[2..].parse().unwrap()))
        .collect::<Vec<(isize, isize)>>();

    (numbers[0], numbers[1], numbers[2])
}

fn parse_machines(puzzle: &str) -> Vec<Machine> {
    puzzle.split("\n\n").map(parse_machine).collect()
}

// solves the following two equations using cramer's system
//
// ap * ax + bp * bx = px
// ap * ay + bp * by = py
//
fn solve_machine(machine: &Machine, offset: isize) -> Vec2 {
    let (ax, ay) = machine.0;
    let (bx, by) = machine.1;
    let (px, py) = (machine.2 .0 + offset, machine.2 .1 + offset);

    let delta = ax * by - ay * bx;

    let ap = ((px * by) - (py * bx)) / delta;
    let bp = ((ax * py) - (ay * px)) / delta;

    if (ap * ax + bp * bx, ap * ay + bp * by) != (px, py) {
        return (0, 0);
    }

    (ap, bp)
}

fn part_one(file: &str) -> usize {
    parse_machines(file)
        .iter()
        .map(|machine| solve_machine(machine, 0))
        .map(|(ap, bp)| 3 * ap + bp)
        .sum::<isize>() as usize
}

fn part_two(file: &str) -> usize {
    parse_machines(file)
        .iter()
        .map(|machine| solve_machine(machine, 10000000000000))
        .map(|(ap, bp)| 3 * ap + bp)
        .sum::<isize>() as usize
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
        assert_eq!(part_one(input), 480);
    }
}
