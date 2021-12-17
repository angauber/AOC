fn ex(file: String) -> u32 {
    let bits = file.lines().collect::<Vec<&str>>();
    let mut ogr = bits.clone();
    let mut csr = bits.clone();

    for col in 0..bits[0].len() {
        if bits.len() == 1  && csr.len() == 1 {
            break
        }
        
        let ogr_column = ogr.iter().map(|s| s.chars().nth(col).unwrap()).collect::<Vec<char>>();
        let csr_column = csr.iter().map(|s| s.chars().nth(col).unwrap()).collect::<Vec<char>>();

        let ogr_filter: char = if ogr_column.iter().filter(|c| **c == '1').count() >= ogr_column.iter().filter(|c| **c == '0').count() { '1' } else { '0' };
        let csr_filter: char = if csr_column.iter().filter(|c| **c == '1').count() >= csr_column.iter().filter(|c| **c == '0').count() { '0' } else { '1' };

        if ogr.len() > 1 {
            ogr.retain(|&number| number.chars().nth(col).unwrap() == ogr_filter);
        }
        if csr.len() > 1 {
            csr.retain(|&number| number.chars().nth(col).unwrap() == csr_filter);
        }
    }

    u32::from_str_radix(&ogr[0], 2).unwrap() * u32::from_str_radix(&csr[0], 2).unwrap()

//    u32::from_str_radix(&gamma_rate, 2).unwrap() * u32::from_str_radix(&epsilon_rate, 2).unwrap()
}

fn main() {
    let args: Vec<String> = std::env::args().collect();

    match args.len() {
        2 => println!("{}", ex(std::fs::read_to_string(&args[1]).expect("Something went wrong reading the file"))),
        _ => println!("Missing input file !"),
    }
}
