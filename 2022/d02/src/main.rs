use std::fs;
use crate::Shape::*;
use crate::RoundOutcome::*;

macro_rules! read_input {
    ($path:expr) => {
        {
            fs::read_to_string($path).expect("Something went wrong while reading the file")
        }
    };
}


#[derive(Debug, Clone)]
enum Shape {
    Rock,
    Paper,
    Scissors,
}

struct Round {
    pub player: Shape,
    pub opponent: Shape,
}

enum RoundOutcome {
    Won,
    Draw,
    Lost,
}

impl Shape {
    pub fn from_letter(letter: &str) -> Result<Self, String> {
        match letter {
            "A" | "X" => Ok(Rock),
            "B" | "Y" => Ok(Paper),
            "C" | "Z" => Ok(Scissors),
            _ => Err(format!("Invalid letter `{}` for Shape", letter)),
        }
    }

    pub fn value(&self) -> usize {
        match self {
            Self::Rock => 1,
            Self::Paper => 2,
            Self::Scissors => 3,
        }
    }

    pub fn outcome(&self, other: &Self) -> RoundOutcome {
        match self {
            Rock => match other {
                Rock => Draw,
                Paper => Lost,
                Scissors => Won,
            },
            Paper => match other {
                Rock => Won,
                Paper => Draw,
                Scissors => Lost,
            },
            Scissors => match other {
                Rock => Lost,
                Paper => Won,
                Scissors => Draw,
            },

        }
    }

    pub fn shape_to_win(&self) -> Self {
        match self {
            Rock => Paper,
            Paper => Scissors,
            Scissors => Rock,
        }
    }

    pub fn shape_to_loose(&self) -> Self {
        match self {
            Rock => Scissors,
            Paper => Rock,
            Scissors => Paper,
        }
    }
}

impl Round {
    pub fn score(&self) -> usize {
        self.player.value() + self.player.outcome(&self.opponent).value()
    }
}

impl RoundOutcome {
    pub fn value(&self) -> usize {
        match self {
            Self::Won => 6,
            Self::Draw => 3,
            Self::Lost => 0,
        }
    }
}

fn part_one(file: &str) -> usize {
    file
        .lines()
        .map(|line| line.trim().split_once(' ').unwrap())
        .map(|(opponent, player)| Round {
            player: Shape::from_letter(player).unwrap(),
            opponent: Shape::from_letter(opponent).unwrap(),
        })
        .fold(0, |total, round| total + round.score())
}

fn part_two(file: &str) -> usize {
    file
        .lines()
        .map(|line| line.trim().split_once(' ').unwrap())
        .map(|(opponent_letter, player_letter)| {
            let opponent_shape = Shape::from_letter(opponent_letter).unwrap();
            let player_shape = Shape::from_letter(player_letter).unwrap();

            Round {
                player: match player_shape {
                    Rock => opponent_shape.shape_to_loose(),
                    Paper => opponent_shape.clone(),
                    Scissors => opponent_shape.shape_to_win(),
                },
                opponent: opponent_shape,
            }
        })
        .fold(0, |total, round| total + round.score())

}

fn main() {
    let input = read_input!("./resources/input");

    println!("Part one answer: {:?}", part_one(&input));
    println!("Part two answer: {:?}", part_two(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let input = read_input!("./resources/example");
        assert_eq!(part_one(&input), 15);
    }

    #[test]
    fn test_part_two() {
        let input = read_input!("./resources/example");
        assert_eq!(part_two(&input), 12);
    }
}
