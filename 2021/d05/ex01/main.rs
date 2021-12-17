struct Overlap {
    row: usize,
    col: usize,
    count: usize,
}

fn ex(file: String) -> usize {
    let lines = file.lines().collect::<Vec<&str>>();
    let mut overlaps: Vec<Overlap> = Vec::new();

    for line in lines {
        let numbers: Vec<usize> = line.split(" -> ")
            .collect::<Vec<&str>>()
            .iter()
            .map(|couple| couple.split(',').collect::<Vec<&str>>())
            .into_iter()
            .flatten()
            .collect::<Vec<&str>>()
            .iter()
            .map(|nb| nb.parse::<usize>().unwrap())
            .collect();

        println!("{:?}", numbers);

        let x1 = numbers[0];
        let y1 = numbers[1];
        let x2 = numbers[2];
        let y2 = numbers[3];

        if x1 == x2 || y1 == y2 {
            for y in if x1 > x2 { x2..x1+1 } else { x1..x2+1 } {
                for x in if y1 > y2 { y2..y1+1 } else { y1..y2+1 } {
                    let pos = overlaps.iter().position(|overlap| overlap.row == y && overlap.col == x);

                    if pos.is_some() {
                        overlaps[pos.unwrap()].count += 1;
                    } else {
                        overlaps.push(Overlap {
                            row: y,
                            col: x,
                            count: 1,
                        });
                    }
                }
            }
        }
    }

    overlaps.iter().filter(|overlap| overlap.count >= 2).count()
}

fn main() {
    let args: Vec<String> = std::env::args().collect();

    match args.len() {
        2 => println!("{}", ex(std::fs::read_to_string(&args[1]).expect("Something went wrong reading the file"))),
        _ => println!("Missing input file !"),
    }
}
