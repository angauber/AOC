use std::env;
use std::fs;

struct Point {
    x: isize,
    y: isize,
    z: isize,
}

impl Point {
    fn new(x: isize, y: isize, z: isize) -> Point {
        Point {
            x: x,
            y: y,
            z: z,
        }
    }

    fn distance(&self, p: &Point) -> usize {
        (((p.x - self.x).pow(2) + (p.y - self.y).pow(2) + (p.z - self.z).pow(2)) as f64).sqrt() as usize
    }

    fn visible(&self, p: &Point) -> bool {
        (self.x - p.x).abs() <= 1000 &&
        (self.y - p.y).abs() <= 1000 &&
        (self.z - p.z).abs() <= 1000
    }
}


fn ex(file: String) -> usize {
    println!("{:?}", file.split("\n\n"));

    0
}

fn main() {
    let args: Vec<String> = env::args().collect();

    match args.len() {
        2 => println!("{}", ex(fs::read_to_string(&args[1]).expect("Something went wrong reading the file"))),
        _ => println!("Missing input file !"),
    }
}
