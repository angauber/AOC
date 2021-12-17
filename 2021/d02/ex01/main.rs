use std::fs;

enum Direction {
   Forward,
   Down,
   Up,
}

struct Move {
    direction: Direction,
    units: i32,
}

fn main() {
    let file: String = fs::read_to_string("../input").expect("Something went wrong reading the file");
    let mut position: i32 = 0;
    let mut depth: i32 = 0;

    for line in file.lines() {
        let tokens = line.split(" ").collect::<Vec<&str>>();
        let units: i32 = tokens[1].parse().unwrap();

        position += match tokens[0] {
            "forward" => units,
            _ => 0,
        };

        depth += match tokens[0] {
            "up" => -1 * units,
            "down" => units,
            _ => 0,
        };
    }

    println!("{}", position * depth);
}
