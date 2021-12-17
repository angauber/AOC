fn ex(file: String) -> u32 {
    let mut gamma_rate: String = String::from("");
    let mut epsilon_rate: String = String::from("");
    let bits = file.lines().collect::<Vec<&str>>();

    for col in 0..bits[0].len() {
        let column = bits.iter()
            .map(|s| s.chars().nth(col).unwrap())
            .collect::<Vec<char>>();

        if column.iter().filter(|c| **c == '1').count() >= column.iter().filter(|c| **c == '0').count() {
            gamma_rate.push('1');
            epsilon_rate.push('0');
        } else {
            gamma_rate.push('0');
            epsilon_rate.push('1');
        }
    }

    println!("{}", gamma_rate);
    println!("{}", epsilon_rate);

    u32::from_str_radix(&gamma_rate, 2).unwrap() * u32::from_str_radix(&epsilon_rate, 2).unwrap()
}

fn main() {
    let args: Vec<String> = std::env::args().collect();

    match args.len() {
        2 => println!("{}", ex(std::fs::read_to_string(&args[1]).expect("Something went wrong reading the file"))),
        _ => println!("Missing input file !"),
    }
}
