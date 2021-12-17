use std::fs;

fn main() {
    let file: String = fs::read_to_string("../input").expect("Something went wrong reading the file");
    let numbers: Vec<i32>;
    let mut last_sum: Option<i32> = None;
    let mut current_sum: i32;
    let mut result: i32 = 0;

    numbers = file.lines()
        .map(|line| line.parse::<i32>().unwrap())
        .collect::<Vec<i32>>();

    for n in 0..numbers.len() - 2 {
        current_sum = numbers.get(n..n+3).unwrap().iter().sum();

        if last_sum.is_some() && current_sum > last_sum.unwrap() {
            result += 1;
        }

        last_sum = Some(current_sum);
    }

    println!("{}", result);
}
