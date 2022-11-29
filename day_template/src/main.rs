use std::fs;

macro_rules! read_input {
    ($path:expr) => {
        {
            fs::read_to_string($path).expect("Something went wrong while reading the file")
        }
    };
}

fn part_one(file: &str) -> Option<usize> {
    None
}

fn part_two(file: &str) -> Option<usize> {
    None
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
        assert_eq!(part_one(&input), None);
    }

    #[test]
    fn test_part_two() {
        let input = read_input!("./resources/example");
        assert_eq!(part_two(&input), None);
    }
}
