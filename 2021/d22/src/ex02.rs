use std::env;
use std::fs;
use std::collections::HashSet;

fn ex(file: String) -> usize {
    0
}

fn main() {
    let args: Vec<String> = env::args().collect();

    match args.len() {
        2 => println!("\nResult: {}", ex(fs::read_to_string(&args[1]).expect("Something went wrong reading the file"))),
        _ => println!("Missing input file !"),
    }
}
