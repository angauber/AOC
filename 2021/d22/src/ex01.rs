use std::env;
use std::fs;
use std::collections::HashSet;
use itertools::Itertools;

type Range = (isize,isize);

fn parse_line(line: &str) -> (Range, Range, Range) {
    (
        line.split_once("x=").unwrap().1.split_once(',').unwrap().0.split("..").map(|nb| nb.parse().unwrap()).collect_tuple().unwrap(),
        line.split_once("y=").unwrap().1.split_once(',').unwrap().0.split("..").map(|nb| nb.parse().unwrap()).collect_tuple().unwrap(),
        line.split_once("z=").unwrap().1.split("..").map(|nb| nb.parse().unwrap()).collect_tuple().unwrap(),
    )
}

fn ex(file: String) -> usize {
    let on_set: Vec<(Range,Range,Range)> = file.lines()
        .filter(|line| &line[..2] == "on")
        .map(|line| parse_line(line))
        .collect();

    let off_set: Vec<(Range,Range,Range)> = file.lines()
        .filter(|line| &line[..3] == "off")
        .map(|line| parse_line(line))
        .collect();

    println!("{:?}", on_set);

    off_set.len()
}

fn main() {
    let args: Vec<String> = env::args().collect();

    match args.len() {
        2 => println!("\nResult: {}", ex(fs::read_to_string(&args[1]).expect("Something went wrong reading the file"))),
        _ => println!("Missing input file !"),
    }
}
