fn ex(file: String) -> usize {
    let mut fishes: Vec<usize> = file.replace("\n", "")
        .split(',').collect::<Vec<&str>>()
        .iter()
        .map(|n| n.parse().unwrap()).collect();
    
    for _ in 0..80 {
        for f in 0..fishes.len() {
            if fishes[f] == 0 {
                fishes[f] = 6;
                fishes.push(8);
            } else {
                fishes[f] -= 1;
            }
        }
    }

    fishes.len()
}

fn main() {
    let args: Vec<String> = std::env::args().collect();

    match args.len() {
        2 => println!("{}", ex(std::fs::read_to_string(&args[1]).expect("Something went wrong reading the file"))),
        _ => println!("Missing input file !"),
    }
}
