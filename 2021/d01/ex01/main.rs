use std::fs;

fn main() {
    let file: String = fs::read_to_string("../input").expect("Something went wrong reading the file");
    let mut last_number: Option<i32> = None;
    let mut current_number;
    let mut result: i32 = 0;

    for line in file.lines() {
        current_number = line.parse::<i32>();

        if current_number.is_ok() { 
            if last_number.is_some() {
                if current_number.as_ref().unwrap() > &last_number.unwrap() {
                    result += 1;
                }
            }

            last_number = current_number.ok();
        }
    }

    println!("{}", result);
}
