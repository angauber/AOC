use std::collections::HashSet;

const CRT_WIDTH: usize = 40;
const CRT_HEIGHT: usize = 6;

struct Circuit {
    register: isize,
    cycle: usize,
    signals: Vec<isize>,
    lit_pixels: HashSet<(usize, usize)>,
}

impl Default for Circuit {
    fn default() -> Self {
        Circuit {
            register: 1,
            cycle: 1,
            signals: Vec::new(),
            lit_pixels: HashSet::new(),
        }
    }
}

impl Circuit {
    pub fn process(&mut self, instruction: Option<isize>) {
        if let Some(nb) = instruction {
            self.cycle();
            self.cycle();
            self.register += nb;
        } else {
            self.cycle()
        }
    }

    fn cycle(&mut self) {
        if self.cycle == 20 || (self.cycle > 20 && (self.cycle - 20) % 40 == 0) {
            self.signals.push(self.cycle as isize * self.register);
        }

        let crt_position = self.cycle - 1;
        let crt_row_position = crt_position % CRT_WIDTH;

        if (self.register - crt_row_position as isize).abs() < 2 {
            self.lit_pixels
                .insert((crt_position / CRT_WIDTH, crt_position % CRT_WIDTH));
        }

        self.cycle += 1;
    }
}

fn parse_instructions(file: &str) -> Vec<Option<isize>> {
    file.lines()
        .map(|line| {
            line.split_once(' ')
                .map(|parts| parts.1.parse::<isize>().unwrap())
        })
        .collect()
}

fn part_one(file: &str) -> isize {
    let mut circuit = Circuit::default();

    for instruction in parse_instructions(file) {
        circuit.process(instruction);
    }

    circuit.signals.into_iter().sum()
}

fn part_two(file: &str) {
    let mut circuit = Circuit::default();

    for instruction in parse_instructions(file) {
        circuit.process(instruction);
    }

    for row in 0..CRT_HEIGHT {
        for col in 0..CRT_WIDTH {
            match circuit.lit_pixels.contains(&(row, col)) {
                true => print!("# "),
                false => print!(". "),
            };
        }
        println!();
    }
}

fn main() {
    let input = include_str!("../resources/input");

    println!("Part one answer: {:?}", part_one(input));
    println!("Part two answer:");
    part_two(input);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let input = include_str!("../resources/example");
        assert_eq!(part_one(input), 13140);
    }

    #[test]
    fn test_part_two() {
        part_two(include_str!("../resources/example"));
    }
}
