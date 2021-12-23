use std::env;
use std::fs;
use std::cmp::max;

#[derive(Clone)]
struct Player {
    position: usize,
    score: usize,
}

impl Player {
    fn roll(&self, total: usize) -> Player {
        let mut player = self.clone();

        player.position += total;
        player.position = ((player.position - 1) % 10) + 1;
        player.score += player.position;

        player
    }
}

fn player_wins(p1: Player, p2: Player, turn_p1: bool, counting_p1: bool) -> usize {
    if p1.score >= 21 {
        return counting_p1 as usize;
    }
    if p2.score >= 21 {
        return !counting_p1 as usize;
    }

    if turn_p1 {
        return 
            1 * player_wins(p1.roll(3), p2.clone(), !turn_p1, counting_p1) +
            3 * player_wins(p1.roll(4), p2.clone(), !turn_p1, counting_p1) +
            6 * player_wins(p1.roll(5), p2.clone(), !turn_p1, counting_p1) +
            7 * player_wins(p1.roll(6), p2.clone(), !turn_p1, counting_p1) +
            6 * player_wins(p1.roll(7), p2.clone(), !turn_p1, counting_p1) +
            3 * player_wins(p1.roll(8), p2.clone(), !turn_p1, counting_p1) +
            1 * player_wins(p1.roll(9), p2.clone(), !turn_p1, counting_p1);
    }

    1 * player_wins(p1.clone(), p2.roll(3), !turn_p1, counting_p1) +
    3 * player_wins(p1.clone(), p2.roll(4), !turn_p1, counting_p1) +
    6 * player_wins(p1.clone(), p2.roll(5), !turn_p1, counting_p1) +
    7 * player_wins(p1.clone(), p2.roll(6), !turn_p1, counting_p1) +
    6 * player_wins(p1.clone(), p2.roll(7), !turn_p1, counting_p1) +
    3 * player_wins(p1.clone(), p2.roll(8), !turn_p1, counting_p1) +
    1 * player_wins(p1.clone(), p2.roll(9), !turn_p1, counting_p1)
}

fn ex(file: String) -> usize {
    let p1 = Player {
        position: file.lines().next().unwrap().split(' ').last().unwrap().parse().unwrap(),
        score: 0,
    };
    let p2 = Player {
        position: file.lines().last().unwrap().split(' ').last().unwrap().parse().unwrap(),
        score: 0,
    };

    let p1_wins = player_wins(p1.clone(), p2.clone(), true, true);
    let p2_wins = player_wins(p1.clone(), p2.clone(), true, false);
    
    println!("p1 wins: {}\np2 wins: {}", p1_wins, p2_wins);

    max(p1_wins, p2_wins)
}

fn main() {
    let args: Vec<String> = env::args().collect();

    match args.len() {
        2 => println!("\nResult: {}", ex(fs::read_to_string(&args[1]).expect("Something went wrong reading the file"))),
        _ => println!("Missing input file !"),
    }
}
