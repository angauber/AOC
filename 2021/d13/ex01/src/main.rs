use std::{env,fs};
use std::collections::HashSet;

fn ex(file: String) -> usize {
    let (beginning, end) = file.split_once("\n\n").unwrap();

    let mut coords: HashSet<(usize,usize)> = beginning.lines()
        .map(|line| line.split_once(',').unwrap())
        .map(|(a,b)| (a.parse().unwrap(), b.parse().unwrap()))
        .collect();

    let mut folds: Vec<(char,usize)> = end.lines()
        .map(|line| line.split_once('=').unwrap())
        .map(|(axis,index)| (axis.chars().last().unwrap(), index.parse().unwrap()))
        .collect();

    for (axis, index) in folds {
        for (x, y) in coords.clone().into_iter() {
            if axis == 'x' && x > index {
                coords.remove(&(x, y));

                let new_coords = (index - (x - index), y);

                if !coords.contains(&new_coords) {
                    coords.insert(new_coords);
                }
            }

           if axis == 'y' && y > index {
                coords.remove(&(x, y));

                let new_coords = (x, index - (y - index));

                if !coords.contains(&new_coords) {
                    coords.insert(new_coords);
                }
            }
        }
        break;
    }

    coords.len()
}

fn main() {
    let args: Vec<String> = env::args().collect();

    match args.len() {
        2 => println!("{}", ex(fs::read_to_string(&args[1]).expect("Something went wrong reading the file"))),
        _ => println!("Missing input file !"),
    }
}
