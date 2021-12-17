use std::env;
use std::fs;

fn ex(file: String) -> usize {
    let mut result = 0;
    let size : usize = file.lines().next().unwrap().len();
    let heatmap : Vec<usize> = file.lines().map(|line| line.chars().map(|char| char.to_digit(10).unwrap() as usize)).into_iter().flatten().collect();

    for (i, n) in heatmap.iter().enumerate() {
        let neighbours: Vec<usize> = vec![
            if i >= 1 { heatmap.get(i - 1) } else { None },
            if i >= size { heatmap.get(i - size) } else { None },
            heatmap.get(i + 1),
            heatmap.get(i + size)
        ]
        .iter()
        .filter(|v| v.is_some())
        .map(|v| *v.unwrap())
        .collect();

        result += match neighbours.iter().filter(|&v| n >= v).count() == 0 {
            true => 1 + n,
            false => 0,
        }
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
