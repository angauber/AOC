use std::env;
use std::fs;
use std::collections::HashMap;

fn syntax_error(line: &str) -> usize {
    let mut chunks = line.to_string();
    let mut buff: String;
    let error_characters = [')', ']', '}', '>'];
    let error_cost = HashMap::from([
        ('(', 1),
        ('[', 2),
        ('{', 3),
        ('<', 4),
    ]);

    while chunks.len() > 0 {
        buff = chunks.replace("()", "").replace("[]", "").replace("{}", "").replace("<>", "");

        if chunks == buff {
            return match chunks.chars().find(|c| error_characters.contains(&c)) {
                Some(_) => 0,
                None => chunks.chars().rev().fold(0, |total, c| total * 5 + error_cost[&c]),
            };
        }

        chunks = buff;
    }

    0
}

fn ex(file: String) -> usize {
    let mut results: Vec<usize> = file.lines().map(syntax_error).filter(|&nb| nb != 0).collect();

    results.sort();

    results[(results.len() - 1) / 2]
}

fn main() {
    let args: Vec<String> = env::args().collect();

    match args.len() {
        2 => println!("{}", ex(fs::read_to_string(&args[1]).expect("Something went wrong reading the file"))),
        _ => println!("Missing input file !"),
    }
}
