use std::env;
use std::fs;
use std::collections::HashMap;

fn syntax_error(line: &str) -> usize {
    let mut chunks = line.to_string();
    let mut buff: String;
    let error_characters = [')', ']', '}', '>'];
    let error_cost = HashMap::from([
        (')', 3),
        (']', 57),
        ('}', 1197),
        ('>', 25137),
    ]);

    while chunks.len() > 0 {
        buff = chunks.replace("()", "").replace("[]", "").replace("{}", "").replace("<>", "");

        if chunks == buff {
            return match chunks.chars().find(|c| error_characters.contains(&c)) {
                Some(c) => error_cost[&c],
                None => 0,
            }
        }

        chunks = buff;
    }

    0
}

fn ex(file: String) -> usize {
    file.lines().map(syntax_error).sum()
}

fn main() {
    let args: Vec<String> = env::args().collect();

    match args.len() {
        2 => println!("{}", ex(fs::read_to_string(&args[1]).expect("Something went wrong reading the file"))),
        _ => println!("Missing input file !"),
    }
}
