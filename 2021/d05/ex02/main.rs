use std::collections::HashMap;
use std::cmp::max;

fn ex(file: String) -> usize {
    let lines = file.lines().collect::<Vec<&str>>();
    let mut overlaps: HashMap<String, usize> = HashMap::new();
    let mut nb = 1;

    for line in lines {
        let numbers: Vec<usize> = line.split(" -> ")
            .collect::<Vec<&str>>()
            .iter()
            .map(|couple| couple.split(',').collect::<Vec<&str>>())
            .into_iter()
            .flatten()
            .collect::<Vec<&str>>()
            .iter()
            .map(|nb| nb.parse::<usize>().unwrap())
            .collect();

        //        println!("{:?}", numbers);
        println!("{} / 500", nb);
        nb +=1;

        let x1 = numbers[0];
        let y1 = numbers[1];
        let x2 = numbers[2];
        let y2 = numbers[3];

        let min_x = if x1 > x2 { x2 } else { x1 };
        let min_y = if y1 > y2 { y2 } else { y1 };
        let max_x = if x2 > x1 { x2 } else { x1 };
        let max_y = if y2 > y1 { y2 } else { y1 };

        let mut x_range = (min_x..max_x+1).collect::<Vec<usize>>();
        let mut y_range = (min_y..max_y+1).collect::<Vec<usize>>();

        if (x1 > x2) {
            x_range.reverse();
        }
        if (y1 > y2) {
            y_range.reverse();
        }

        let x_len = x_range.len();
        let y_len = y_range.len();

        for index in 0..max(x_len, y_len) {
            let k = format!("{}_{}", x_range[if x_len > 1 { index } else { 0 } ], y_range[if y_len > 1 { index } else { 0 }]);

            let count = overlaps.entry(k).or_insert(0);
            *count += 1;
        }
    }

    overlaps.iter().filter(|(_,&count)| count >= 2).count()
}

fn main() {
    let args: Vec<String> = std::env::args().collect();

    match args.len() {
        2 => println!("{}", ex(std::fs::read_to_string(&args[1]).expect("Something went wrong reading the file"))),
        _ => println!("Missing input file !"),
    }
}
