#![feature(let_chains)]

use std::{
    cmp::max,
    collections::{HashMap, HashSet},
    iter::Cycle,
    iter::Enumerate,
    slice::Iter,
};
use strum::IntoEnumIterator;
use strum_macros::EnumIter;

#[derive(Debug, PartialEq, Eq, Hash, Clone)]
struct Position(isize, isize);

impl Position {
    fn shift(&self, shift: (isize, isize)) -> Self {
        Position(self.0 + shift.0, self.1 + shift.1)
    }
}

#[derive(Debug)]
enum Jet {
    Left,
    Right,
}

impl Jet {
    fn get_shift(&self) -> (isize, isize) {
        match &self {
            Jet::Left => (-1, 0),
            Jet::Right => (1, 0),
        }
    }
}

#[derive(Debug, Clone, EnumIter)]
enum Shape {
    HorizontalLine,
    PLus,
    Angle,
    VerticalLine,
    Square,
}

impl Shape {
    fn get_squares(&self, height: isize) -> Vec<Position> {
        match self {
            Shape::HorizontalLine => (2..=5).map(|col| Position(col, height)).collect(),
            Shape::PLus => vec![
                Position(3, height),
                Position(2, height + 1),
                Position(3, height + 1),
                Position(4, height + 1),
                Position(3, height + 2),
            ],
            Shape::Angle => vec![
                Position(2, height),
                Position(3, height),
                Position(4, height),
                Position(4, height + 1),
                Position(4, height + 2),
            ],
            Shape::VerticalLine => vec![
                Position(2, height),
                Position(2, height + 1),
                Position(2, height + 2),
                Position(2, height + 3),
            ],
            Shape::Square => vec![
                Position(2, height),
                Position(3, height),
                Position(2, height + 1),
                Position(3, height + 1),
            ],
        }
    }
}

#[derive(Debug, Clone)]
struct Rock {
    shape: Shape,
    squares: Vec<Position>,
}

impl Rock {
    fn shift(&self, shift: (isize, isize)) -> Option<Self> {
        let shifted = Rock {
            shape: self.shape.clone(),
            squares: self
                .squares
                .iter()
                .map(|square| square.shift(shift))
                .collect(),
        };

        shifted
            .squares
            .iter()
            .all(|square| square.1 >= 0 && square.0 >= 0 && square.0 <= 6)
            .then_some(shifted)
    }
}

struct Chamber<'i> {
    jets: Cycle<Enumerate<Iter<'i, Jet>>>,
    shapes: Cycle<Enumerate<ShapeIter>>,
    fixed_rocks: HashSet<Position>,
    current_height: usize,
    shape_count: usize,
    history: HashMap<(usize, usize), (usize, usize)>,
}

impl Chamber<'_> {
    fn fall_down(&mut self) -> Option<(usize, usize)> {
        let (shape_index, shape) = self.shapes.next().unwrap();

        let mut rock = Rock {
            shape: shape.clone(),
            squares: shape.get_squares(self.current_height as isize + 3),
        };

        loop {
            let (jet_index, jet) = self.jets.next().unwrap();

            // apply jet gaz if possible
            if let Some(shifted_rock) = self.shift(&rock, jet.get_shift()) {
                rock = shifted_rock;
            }

            // shift rock down if possible
            if let Some(shifted_rock) = self.shift(&rock, (0, -1)) {
                rock = shifted_rock;
            } else {
                self.fix(rock);

                let cycle_match = self.history.get(&(shape_index, jet_index)).copied();

                self.history.insert(
                    (shape_index, jet_index),
                    (self.shape_count, self.current_height),
                );

                return cycle_match.map(|(cycle_count, cycle_height)| {
                    (
                        self.shape_count - cycle_count,
                        self.current_height - cycle_height,
                    )
                });
            }
        }
    }

    fn shift(&self, rock: &Rock, shift: (isize, isize)) -> Option<Rock> {
        rock.shift(shift).and_then(|shifted_rock| {
            shifted_rock
                .squares
                .iter()
                .all(|square| !self.fixed_rocks.contains(square))
                .then_some(shifted_rock)
        })
    }

    fn fix(&mut self, rock: Rock) {
        for square in rock.squares {
            self.current_height = max(self.current_height, square.1 as usize + 1);
            self.fixed_rocks.insert(square);
        }

        self.shape_count += 1;
    }
}

fn parse_jets(input: &str) -> Vec<Jet> {
    input
        .trim()
        .chars()
        .map(|c| match c {
            '<' => Jet::Left,
            '>' => Jet::Right,
            c => panic!("Unsupported jet `{}`", c),
        })
        .collect()
}

fn part_one(file: &str) -> usize {
    let jets = parse_jets(file);

    let mut game = Chamber {
        jets: jets.iter().enumerate().cycle(),
        shapes: Shape::iter().enumerate().cycle(),
        fixed_rocks: HashSet::new(),
        current_height: 0,
        shape_count: 0,
        history: HashMap::new(),
    };

    for _i in 0..2022 {
        game.fall_down();
    }

    game.current_height
}

fn part_two(file: &str) -> usize {
    let jets = parse_jets(file);

    let mut game = Chamber {
        jets: jets.iter().enumerate().cycle(),
        shapes: Shape::iter().enumerate().cycle(),
        fixed_rocks: HashSet::new(),
        current_height: 0,
        shape_count: 0,
        history: HashMap::new(),
    };

    let iterations = 1000000000000;

    for i in 0..iterations {
        let cycle = game.fall_down();

        if let Some((cycle_count, cycle_height)) = cycle && i % cycle_count == 0 {
            let cycles_done = i / cycle_count;
            let cycles_left = (iterations / cycle_count) - cycles_done;
            let iterations_left = (iterations % cycle_count) - 1;

            for _ in 0..iterations_left {
                game.fall_down();
            }

            return game.current_height + cycles_left * cycle_height;
        }
    }

    game.current_height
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
        assert_eq!(part_one(input), 3068);
    }

    #[test]
    fn test_part_two() {
        let input = include_str!("../resources/example");
        assert_eq!(part_two(input), 1514285714288);
    }
}
