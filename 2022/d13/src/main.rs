#[derive(Debug)]
enum Value {
    Integer(usize),
    List(Vec<Value>),
}

#[derive(Debug)]
struct Pair {
    left: Vec<Value>,
    right: Vec<Value>,
}

fn parse_packet(packet: &str) -> Vec<Value> {
    let mut values = vec![];
    let mut chars = packet.chars().filter(|&c| c != ',');

    let mut current = chars.next();

    while let Some(n) = current.and_then(|c| c.to_digit(10)) {
        values.push(Value::Integer(n.try_into().unwrap()));
        current = chars.next();
    }

    // start of list
    // could be more after that so we might want to append with parse packet...

    if let Some(c) = current { // start of list
        println!("we have got some ! current: {} rest: {}", c, chars.collect::<String>());
        // we should push a Value::List with the content of parse_packet recursive call
    }

    values
}

fn parse_pair(pair: &str) -> Pair {
    let (first, second) = pair.split_once('\n').unwrap();

    Pair {
        left: parse_packet(&first[1..first.len() - 1]),
        right: parse_packet(&second[1..second.len() - 1]),
    }
}

fn part_one(file: &str) -> usize {
    let pairs: Vec<Pair> = file.split("\n\n").map(parse_pair).collect();

    for (i, p) in pairs.iter().enumerate() {
        println!("Pair {} => {:?}", i+1, p);
    }

    0
}

fn part_two(file: &str) -> usize {
    0
}

fn main() {
    let input = include_str!("../resources/input");

    println!("Part one answer: {:?}", part_one(&input));
    println!("Part two answer: {:?}", part_two(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let input = include_str!("../resources/example");
        assert_eq!(part_one(input), 0);
    }

    #[test]
    fn test_part_two() {
        let input = include_str!("../resources/example");
        assert_eq!(part_two(input), 0);
    }
}
