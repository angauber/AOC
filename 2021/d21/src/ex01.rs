use std::env;
use std::fs;
use std::cmp::min;

struct Player {
    position: usize,
    score: usize,
}

fn ex(file: String) -> usize {
    let mut p1 = Player {
        position: file.lines().next().unwrap().split(' ').last().unwrap().parse().unwrap(),
        score: 0,
    };
    let mut p2 = Player {
        position: file.lines().last().unwrap().split(' ').last().unwrap().parse().unwrap(),
        score: 0,
    };
    let mut turns = 0;
    let mut die = 0;

    while p1.score < 1000 && p2.score < 1000 {
        let mut player = match turns % 2 == 0 {
            true => &mut p1,
            false => &mut p2,
        };

        print!("Player {} rolls ", turns % 2 + 1);

        for n in 0..3 {
            die += 1;
            player.position += ((die - 1) % 100) + 1;
            print!("{} ", ((die - 1) % 100) + 1);
        }
        player.position = ((player.position - 1) % 10) + 1;
        player.score += player.position;

        println!("and moves to space {} for a total score of {}.", player.position, player.score);

        turns += 1;
    }

    min(p1.score, p2.score) * die
}

fn main() {
    let args: Vec<String> = env::args().collect();

    match args.len() {
        2 => println!("\nResult: {}", ex(fs::read_to_string(&args[1]).expect("Something went wrong reading the file"))),
        _ => println!("Missing input file !"),
    }
}
