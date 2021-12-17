use std::{env,fs};
use itertools::Itertools;
use std::collections::HashMap;

type Pair = (char, char);

fn ex(file: String) -> usize {
    let (polymer_template, pair_insertion_rules) = file.split_once("\n\n").unwrap();

    let mut pair_occurences: HashMap<Pair, usize> = HashMap::new();

    ddsassss


    let mut character_occurences: HashMap<char, usize> = HashMap::new();

    let rules: HashMap<Pair, char> = pair_insertion_rules.lines()
        .map(|line| line.split_once(" -> ").unwrap())
        .map(|(p,m)| ((p.chars().next().unwrap(), p.chars().last().unwrap()), m.chars().next().unwrap()))
        .collect();

    for character in polymer_template.chars() {
        *character_occurences.entry(character).or_insert(0) += 1;
    }

    for pair in polymer_template.chars().tuple_windows() {
        *pair_occurences.entry(pair).or_insert(0) += 1;
    }

    for s in 0..40 {
        let mut new_pair_occurences: HashMap<Pair, usize> = HashMap::new();

        for (pair, count) in pair_occurences.into_iter() {
            let new_character = *rules.get(&pair).unwrap();

            *new_pair_occurences.entry((pair.0, new_character)).or_insert(0) += count;
            *new_pair_occurences.entry((new_character, pair.1)).or_insert(0) += count;

            *character_occurences.entry(new_character).or_insert(0) += count;
        }

        pair_occurences = new_pair_occurences;
    }

    character_occurences.values().max().unwrap() - character_occurences.values().min().unwrap()
}

fn main() {
    let args: Vec<String> = env::args().collect();

    match args.len() {
        2 => println!("{}", ex(fs::read_to_string(&args[1]).expect("Something went wrong reading the file"))),
        _ => println!("Missing input file !"),
    }
}
