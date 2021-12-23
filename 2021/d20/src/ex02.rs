use std::env;
use std::fs;
use std::collections::HashSet;
use std::convert::TryInto;

type Algorithm = [bool; 512];
type Coordinates = (isize, isize);
type Bounds = ((isize, isize), (isize, isize));

fn decimal_number(number: [bool; 9]) -> usize {
    (0..9).map(|i| number[8 - i] as usize * 2_usize.pow(i as u32)).sum()
}

fn enhance(algorithm: Algorithm, image: HashSet<Coordinates>, bounds: Bounds, count: usize) -> usize {
    let mut output: HashSet<Coordinates> = HashSet::new();

    let t: isize = (count % 2) as isize;

    let rows: (isize, isize) = (bounds.0.0 + t, bounds.0.1 - t);
    let cols: (isize, isize) = (bounds.1.0 + t, bounds.1.1 - t);

    for row in rows.0..rows.1 {
        for col in cols.0..cols.1 {
            let index = decimal_number([
                image.contains(&(row - 1, col - 1)),
                image.contains(&(row - 1, col)),
                image.contains(&(row - 1, col + 1)),
                image.contains(&(row, col - 1)),
                image.contains(&(row, col)),
                image.contains(&(row, col + 1)),
                image.contains(&(row + 1, col - 1)),
                image.contains(&(row + 1, col)),
                image.contains(&(row + 1, col + 1)),
            ]);

            if algorithm[index] {
                output.insert((row, col));
            }
        }
    }

    match count {
        1 => output.len(),
        _ => enhance(
            algorithm,
            output,
            (rows, cols),
            count - 1
        ),
    }
}

fn ex(file: String) -> usize {
    let iterations: isize = 50;
    let (ea, ii) = file.split_once("\n\n").unwrap();

    let algorithm: Algorithm = ea.chars().map(|c| c == '#').collect::<Vec<bool>>().try_into().unwrap();
    let mut image: HashSet<Coordinates> = HashSet::new();
    
    let bounds: Bounds = (
        (-iterations * 2, ii.lines().count() as isize + iterations * 2),
        (-iterations * 2, ii.lines().next().unwrap().chars().count() as isize + iterations * 2)
    );

    for (row, chrs) in ii.lines().enumerate() {
        for (col, chr) in chrs.chars().enumerate() {
            if chr == '#' {
                image.insert((row as isize, col as isize));
            }
        }
    }

    enhance(algorithm, image, bounds, iterations as usize)
}

fn main() {
    let args: Vec<String> = env::args().collect();

    match args.len() {
        2 => println!("\nResult: {}", ex(fs::read_to_string(&args[1]).expect("Something went wrong reading the file"))),
        _ => println!("Missing input file !"),
    }
}
