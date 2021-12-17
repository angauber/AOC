fn ex(file: String) -> i32 {
    let lines = file.lines().collect::<Vec<&str>>();

    let mut numbers: Vec<i32> = lines[0].split(',').map(|c| c.parse().unwrap()).collect();
    let mut bingo_boards: Vec<Vec<Vec<i32>>> = Vec::new();
    let mut i: usize = 2;
    let mut won_boards: Vec<usize> = Vec::new();
    let mut last_number: i32 = 0;
    let mut last_unmarked_cells: i32 = 0;

    while i < lines.len() {
        let mut bingo_board = Vec::new();

        for j in 0..5 {
            bingo_board.push(lines[i + j].split_whitespace().map(|c| c.parse().unwrap()).collect());
        }

        bingo_boards.push(bingo_board);
        i += 6;
    }

    numbers.reverse();

    while numbers.len() > 0 {
        let number: i32 = numbers.pop().unwrap();

        for b in 0..bingo_boards.len() {
            for i in 0..bingo_boards[b].len() {
                for j in 0..bingo_boards[b][i].len() {
                    if bingo_boards[b][i][j] == number {
                        bingo_boards[b][i][j] = -1;
                    }
                }
            }

            if !won_boards.contains(&b) && is_won(bingo_boards[b].clone()) {
                won_boards.push(b);
                last_number = number;
                last_unmarked_cells = unmarked_cells_sum(bingo_boards[b].clone());
            }
        }
    }

    last_unmarked_cells * last_number
}

fn is_won(bingo_board: Vec<Vec<i32>>) -> bool { 
    for n in 0..bingo_board.len() {
        if bingo_board[n].iter().filter(|n| **n != -1).count() == 0 {
            return true;
        }

        if bingo_board.iter().map(|numbers| numbers[n]).filter(|n| *n != -1).count() == 0 {
            return true;
        }
    }

    false
}

fn unmarked_cells_sum(bingo_board: Vec<Vec<i32>>) -> i32 {
    bingo_board.into_iter().flatten().filter(|n| *n != -1).sum()
}

fn main() {
    let args: Vec<String> = std::env::args().collect();

    match args.len() {
        2 => println!("{}", ex(std::fs::read_to_string(&args[1]).expect("Something went wrong reading the file"))),
        _ => println!("Missing input file !"),
    }
}
