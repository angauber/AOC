use std::env;
use std::fs;
use std::collections::HashMap;

fn ex(file: String) -> usize {
    let mut crabs: HashMap<usize,usize> = HashMap::new();
    let mut fuel_cost: HashMap<usize,usize> = HashMap::new();

    file.replace("\n", "")
        .split(',')
        .map(|p| p.parse().unwrap())
        .for_each(|position: usize| *crabs.entry(position).or_insert(0) += 1);

    let min: usize = *crabs.keys().min().unwrap();
    let max: usize = *crabs.keys().max().unwrap() + 1;

    let mut crabs_cost: HashMap<usize,Vec<usize>> = HashMap::new();

    for available_position in min..max {
        crabs_cost.insert(
            available_position,
            (min..max).map(|n| (available_position as i32 - n as i32).abs() as usize)
                .map(|n| (0..n+1).sum())
                .collect()
        );
    }

    for available_position in min..max {
        fuel_cost.insert(
            available_position,
            (min..max).map(|n| crabs_cost[&n][available_position] * crabs.get(&n).unwrap_or(&0)).sum()
        );
    }
  
    *fuel_cost.values().min().unwrap()
}

fn main() {
    let args: Vec<String> = env::args().collect();

    match args.len() {
        2 => println!("{}", ex(fs::read_to_string(&args[1]).expect("Something went wrong reading the file"))),
        _ => println!("Missing input file !"),
    }
}
