use std::env;
use std::fs;
use std::collections::HashMap;

fn signals_are_equals(signal_zero: &str, signal_one: &str) -> bool {
    let mut equals: usize = 0;

    for z in signal_zero.chars() {
        for o in signal_one.chars() {
            equals += match z == o {
                true => 1,
                false => 0,
            }
        }
    }

    signal_zero.len() == signal_one.len() && signal_zero.len() == equals
}

fn matching_segments(needle: &str, haystack: &str) -> usize {
    needle.chars().filter(|&n| haystack.contains(n)).count()

}

fn ex(file: String) -> usize {
    let lines: Vec<&str> = file.lines().collect();
    let mut result: usize = 0;

    for line in lines {
        let result_digits: Vec<&str> = line.split(" | ").last().unwrap().split(' ').collect();
        let signals: Vec<&str> = line.split(" | ").next().unwrap().split(' ').collect();
        let mut map: HashMap<usize, &str> = HashMap::new();

        // Compute by length
        for digit_signals in &signals {
            let digit: Option<usize> = match digit_signals.len() {
                2 => Some(1),
                4 => Some(4),
                3 => Some(7),
                7 => Some(8),
                _ => None,
            };

            if digit.is_some() {
                map.insert(digit.unwrap(), digit_signals);
            }
        }

        for digit_signals in &signals {
            let mut digit: Option<usize> = None;

            if digit_signals.len() == 5 && matching_segments(digit_signals, map.get(&1).unwrap()) == map.get(&1).unwrap().len() {
                digit = Some(3);
            }

            if digit_signals.len() == 6 && matching_segments(digit_signals, map.get(&1).unwrap()) == 1 {
                digit = Some(6);
            }

            if digit_signals.len() == 6 && matching_segments(digit_signals, map.get(&4).unwrap()) == map.get(&4).unwrap().len() {
                digit = Some(9);
            }

            if digit.is_some() {
                map.insert(digit.unwrap(), digit_signals);
            }
        }

        for digit_signals in &signals {
            let mut digit: Option<usize> = None;

            if digit_signals.len() == 6 && digit_signals != map.get(&9).unwrap() && digit_signals != map.get(&6).unwrap(){
                digit = Some(0);
            }

            if digit_signals.len() == 5 {
                if matching_segments(digit_signals, map.get(&6).unwrap()) == map.get(&6).unwrap().len() - 1 {
                    digit = Some(5);
                } else if digit_signals != map.get(&3).unwrap() {
                    digit = Some(2);
                }
            }

            if digit.is_some() {
                map.insert(digit.unwrap(), digit_signals);
            }
        }

        let mut line_result: String = "".to_string();

        for result_signals in &result_digits {
            for (digit, digit_signals) in &map {
                if signals_are_equals(result_signals, digit_signals) {
                    line_result.push(digit.to_string().chars().next().unwrap());
                }
            }
        }

        result += line_result.parse::<usize>().unwrap();
    }

    result
}

fn main() {
    let args: Vec<String> = env::args().collect();

    match args.len() {
        2 => println!("{}", ex(fs::read_to_string(&args[1]).expect("Something went wrong reading the file"))),
        _ => println!("Missing input file !"),
    }
}
