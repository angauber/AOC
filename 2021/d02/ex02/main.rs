use std::env;
use std::fs;

fn ex(file: String) -> i32 {
    let mut position: i32 = 0;
    let mut depth: i32 = 0;
    let mut aim: i32 = 0;

    for line in file.lines() {
        let tokens = line.split(" ").collect::<Vec<&str>>();
        let units: i32 = tokens[1].parse().unwrap();

        if tokens[0] == "forward" {
            position += units;
            depth += aim * units;
        }

        aim += match tokens[0] {
            "up" => -1 * units,
            "down" => units,
            _ => 0,
        };
    }

    position * depth
}

fn main() {
    let args: Vec<String> = env::args().collect();

    match args.len() {
        2 => println!("{}", ex(fs::read_to_string(&args[1]).expect("Something went wrong reading the file"))),
        _ => println!("Missing input file !"),
    }
}
