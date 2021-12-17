fn ex(file: String) -> u64 {
    let mut fish_count: [u64; 9] = file.replace("\n", "")
        .split(',')
        .map(|n| n.parse().unwrap())
        .fold([0; 9], |mut a, f:usize| {a[f] += 1; a});

    // thx anons..
    for _ in 0..256 {
        let fish_zd_count = fish_count[0];

        for f in 0..6 {
            fish_count[f] = fish_count[f + 1];
        }

        fish_count[6] = fish_count[7] + fish_zd_count;
        fish_count[7] = fish_count[8];
        fish_count[8] = fish_zd_count;
    }

    fish_count.iter().sum::<u64>()
}

fn main() {
    let args: Vec<String> = std::env::args().collect();

    match args.len() {
        2 => println!("{}", ex(std::fs::read_to_string(&args[1]).expect("Something went wrong reading the file"))),
        _ => println!("Missing input file !"),
    }
}
