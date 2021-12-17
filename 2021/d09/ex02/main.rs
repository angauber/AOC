use std::env;
use std::fs;

fn basin_size(heatmap: &mut Vec<Vec<usize>>, i: usize, j: usize) -> usize {
    if heatmap[i][j] == 9 {
        return 0;
    }

    heatmap[i][j] = 9;

    1 +
    if j == 0 { 0 } else { basin_size(heatmap, i, j - 1) } +
    if j >= heatmap[0].len() - 1 { 0 } else { basin_size(heatmap, i, j + 1) } +
    if i == 0 { 0 } else { basin_size(heatmap, i - 1, j) } +
    if i >= heatmap.len() - 1 { 0 } else { basin_size(heatmap, i + 1, j) }
}

fn ex(file: String) -> usize {
    let mut results: Vec<usize> = Vec::new();
    let mut heatmap : Vec<Vec<usize>> = file.lines().map(|line| line.chars().map(|char| char.to_digit(10).unwrap() as usize).collect()).collect();

    for i in 0..heatmap.len() {
        for j in 0..heatmap[i].len() {
            if heatmap[i][j] != 9 {
                let r = basin_size(&mut heatmap, i, j);
                println!("res => {}", r);
                results.push(r);
            }
        }
    }

    results.sort_by(|a, b| b.cmp(a));

    println!("{:?}", results);

    results.iter().take(3).product()
}

fn main() {
    let args: Vec<String> = env::args().collect();

    match args.len() {
        2 => println!("{}", ex(fs::read_to_string(&args[1]).expect("Something went wrong reading the file"))),
        _ => println!("Missing input file !"),
    }
}
