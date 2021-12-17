use std::env;
use std::fs;

fn ex(file: String) -> usize {
    let lines : Vec<&str> = file.lines().collect();
    let digit_segments: [usize;10] = [6, 2, 5, 5, 4, 5, 6, 3, 7, 6];
    let mut result: usize = 0;

    for line in lines {
        let digits: Vec<&str> = line.split(" | ").last().unwrap().split(' ').collect();

        result += digits
            .iter()
            .filter(|segments| digit_segments
                .iter()
                .filter(|&&segment_count| segment_count == segments.len())
                .count() == 1
            )
            .count();
    }

    result
}

fn main() {
    let args: Vec<String> = env::args().collect();

    match args.len() {
        2 => println!("{}", ex(fs::read_to_string(&args[1]).expect("Something went wrong reading the file"))),
        _ => println!("Missing input file !"),
    }
}