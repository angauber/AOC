use std::{env,fs};
use std::collections::HashSet;

fn ex(file: String) {
    let (beginning, end) = file.split_once("\n\n").unwrap();

    let mut coords: HashSet<(usize,usize)> = beginning.lines()
        .map(|line| line.split_once(',').unwrap())
        .map(|(a,b)| (a.parse().unwrap(), b.parse().unwrap()))
        .collect();

    let folds: Vec<(char,usize)> = end.lines()
        .map(|line| line.split_once('=').unwrap())
        .map(|(axis,index)| (axis.chars().last().unwrap(), index.parse().unwrap()))
        .collect();

    for (axis, index) in folds {
        for (x, y) in coords.clone().into_iter() {
            if axis == 'x' && x > index {
                coords.remove(&(x, y));
                coords.insert((index - (x - index), y));
            }

            if axis == 'y' && y > index {
                coords.remove(&(x, y));
                coords.insert((x, index - (y - index)));
            }
        }
    }

    let x_max = *coords.iter().map(|(x,_)| x).max().unwrap() + 1;
    let y_max = *coords.iter().map(|(_,y)| y).max().unwrap() + 1;

    (0..y_max).for_each(|y|
        println!("{}", (0..x_max).map(|x|
                match coords.contains(&(x, y)) {
                    true => '#',
                    false => ' '
                }).
            collect::<String>()
        )
    );
}

fn main() {
    let args: Vec<String> = env::args().collect();

    match args.len() {
        2 => ex(fs::read_to_string(&args[1]).expect("Something went wrong reading the file")),
        _ => println!("Missing input file !"),
    }
}
