use std::env;
use std::fs;

type Grid = Vec<Vec<Option<i32>>>;

fn flash(octopus_grid: &mut Grid, flashes: &mut usize, n: i32, m: i32) {
    if n < 0 || m < 0 || n > 9 || m > 9 {
        return ;
    }

    let i = n as usize;
    let j = m as usize;

    if octopus_grid[i][j].is_some() {
        octopus_grid[i][j] = Some(octopus_grid[i][j].unwrap() + 1);

        if octopus_grid[i][j].unwrap() > 9 {
            octopus_grid[i][j] = None;
            *flashes += 1;

            flash(octopus_grid, flashes, n - 1, m - 1);
            flash(octopus_grid, flashes, n - 1, m);
            flash(octopus_grid, flashes, n - 1, m + 1);
            flash(octopus_grid, flashes, n, m  + 1);
            flash(octopus_grid, flashes, n + 1, m + 1);
            flash(octopus_grid, flashes, n + 1, m);
            flash(octopus_grid, flashes, n + 1, m - 1);
            flash(octopus_grid, flashes, n, m - 1);
        }
    }
}

fn ex(file: String) -> usize {
    let mut octopus_grid: Grid = file.lines().map(|l| l.chars().map(|c| Some(c.to_digit(10).unwrap() as i32)).collect()).collect();
    let mut flashes: usize = 0;
    let mut l: usize = 1;

    loop {
        for i in 0..10 {
            for j in 0..10 {
                octopus_grid[i][j] = match octopus_grid[i][j] {
                    Some(n) => Some(n + 1),
                    None => Some(1),
                }
            }
        }

        let previous_flash_count = flashes;

        for i in 0..10 {
            for j in 0..10 {
                if octopus_grid[i][j].unwrap_or(0) > 9 {
                    flash(&mut octopus_grid, &mut flashes, i as i32, j as i32);
                }
            }
        }

        if flashes - previous_flash_count == 100 {
            return l;
        }

        l += 1;
    }
}

fn main() {
    let args: Vec<String> = env::args().collect();

    match args.len() {
        2 => println!("{}", ex(fs::read_to_string(&args[1]).expect("Something went wrong reading the file"))),
        _ => println!("Missing input file !"),
    }
}




