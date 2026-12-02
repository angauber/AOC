#[derive(Debug)]
enum Opcode {
    Adv,
    Bxl,
    Bst,
    Jnz,
    Bxc,
    Out,
    Bdv,
    Cdv,
}

impl From<usize> for Opcode {
    fn from(value: usize) -> Self {
        match value {
            0 => Self::Adv,
            1 => Self::Bxl,
            2 => Self::Bst,
            3 => Self::Jnz,
            4 => Self::Bxc,
            5 => Self::Out,
            6 => Self::Bdv,
            7 => Self::Cdv,
            _ => panic!("unexpected opcode"),
        }
    }
}

#[derive(Debug)]
struct Computer {
    register_a: usize,
    register_b: usize,
    register_c: usize,
    program: Vec<usize>,
    jumped: bool,
    pointer: usize,
    output: Vec<usize>,
}

fn parse_computer(puzzle: &str) -> Computer {
    let (registers_puzzle, program_puzzle) = puzzle.split_once("\n\n").unwrap();

    let registers: Vec<usize> = registers_puzzle
        .lines()
        .map(|register| register.split_once(": ").unwrap().1.parse().unwrap())
        .collect();

    let program: Vec<usize> = program_puzzle
        .split_once(": ")
        .unwrap()
        .1
        .trim()
        .split(',')
        .map(|nb| nb.parse().unwrap())
        .collect();

    Computer::new((registers[0], registers[1], registers[2]), program)
}

impl Computer {
    pub fn new(registers: (usize, usize, usize), program: Vec<usize>) -> Self {
        Computer {
            register_a: registers.0,
            register_b: registers.1,
            register_c: registers.2,
            program,
            jumped: false,
            pointer: 0,
            output: vec![],
        }
    }

    pub fn run(&mut self) -> &Self {
        while self.pointer < self.program.len() {
            self.jumped = false;

            match self.opcode() {
                Opcode::Adv => self.adv(),
                Opcode::Bxl => self.bxl(),
                Opcode::Bst => self.bst(),
                Opcode::Jnz => self.jnz(),
                Opcode::Bxc => self.bxc(),
                Opcode::Out => self.out(),
                Opcode::Bdv => self.bdv(),
                Opcode::Cdv => self.cdv(),
            }

            if !self.jumped {
                self.pointer += 2;
            }
        }

        self
    }

    pub fn ra(&self) -> usize {
        self.register_a
    }

    pub fn rb(&self) -> usize {
        self.register_b
    }

    pub fn rc(&self) -> usize {
        self.register_c
    }

    pub fn output(&self) -> String {
        self.output
            .iter()
            .map(|n| n.to_string())
            .collect::<Vec<String>>()
            .join(",")
    }

    fn opcode(&self) -> Opcode {
        Opcode::from(self.program[self.pointer])
    }

    fn operand(&self) -> usize {
        self.program[self.pointer + 1]
    }

    fn combo(&self) -> usize {
        match self.operand() {
            n if n < 4 => n,
            4 => self.register_a,
            5 => self.register_b,
            6 => self.register_c,
            _ => panic!("unexpected combo operand"),
        }
    }

    fn combo_pow(&self, base: usize) -> usize {
        base.pow(self.combo() as u32)
    }

    fn adv(&mut self) {
        self.register_a /= self.combo_pow(2);
    }

    fn bxl(&mut self) {
        self.register_b ^= self.operand();
    }

    fn bst(&mut self) {
        self.register_b = self.combo() % 8;
    }

    fn jnz(&mut self) {
        if self.register_a == 0 {
            return;
        }

        self.pointer = self.operand();
        self.jumped = true;
    }

    fn bxc(&mut self) {
        self.register_b ^= self.register_c;
    }

    fn out(&mut self) {
        self.output.push(self.combo() % 8);
    }

    fn bdv(&mut self) {
        self.register_b = self.register_a / self.combo_pow(2)
    }

    fn cdv(&mut self) {
        self.register_c = self.register_a / self.combo_pow(2)
    }
}

fn part_one(file: &str) -> String {
    let mut computer = parse_computer(file);

    computer.run().output()
}

fn part_two(file: &str) -> usize {
    for a in 0..100 {
        let mut computer = parse_computer(file);

        computer.register_a = a;

        computer.run();

        println!(
            "ira: {} | ra: {} | output: {}",
            a,
            computer.ra(),
            computer.output()
        );
    }

    0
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
        let mut c0 = Computer::new((0, 0, 9), vec![2, 6]);
        c0.run();
        assert_eq!(c0.rb(), 1);

        let mut c1 = Computer::new((10, 0, 0), vec![5, 0, 5, 1, 5, 4]);
        c1.run();
        assert_eq!(c1.output(), "0,1,2".to_string());

        let mut c2 = Computer::new((2024, 0, 0), vec![0, 1, 5, 4, 3, 0]);
        c2.run();
        assert_eq!(c2.output(), "4,2,5,6,7,7,7,7,3,1,0".to_string());
        assert_eq!(c2.ra(), 0);

        let mut c3 = Computer::new((0, 29, 0), vec![1, 7]);
        c3.run();
        assert_eq!(c3.rb(), 26);

        let mut c4 = Computer::new((0, 2024, 43690), vec![4, 0]);
        c4.run();
        assert_eq!(c4.rb(), 44354);

        let mut example = Computer::new((729, 0, 0), vec![0, 1, 5, 4, 3, 0]);
        example.run();
        assert_eq!(example.output(), "4,6,3,5,6,3,5,2,1,0".to_string());
    }
}
