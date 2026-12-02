use std::collections::BTreeSet;

type Computer = String;
type Connection = BTreeSet<Computer>;
type Network = BTreeSet<Connection>;

fn parse_connections(puzzle: &str) -> Vec<Connection> {
    puzzle
        .lines()
        .map(|connection| connection.split_once('-').unwrap())
        .map(|(a, b)| BTreeSet::from([a.to_string(), b.to_string()]))
        .collect()
}

fn connected(connections: &[Connection], computer: &Computer) -> Connection {
    connections
        .iter()
        .filter(|connection| connection.contains(computer))
        .flatten()
        .cloned()
        .collect()
}

fn build_network(connections: Vec<Connection>) -> Network {
    let mut network: BTreeSet<Connection> = BTreeSet::new();

    // for each connections between computers n
    // find all computers m that are all connected to n
    // for all of them form a new connection (n, m)
    for connection in connections.clone() {
        let connected: Connection = connection
            .clone()
            .into_iter()
            .map(|computer| connected(&connections, &computer))
            .reduce(|connection, connected| connection.intersection(&connected).cloned().collect())
            .unwrap()
            .into_iter()
            .collect();

        for computer in connected {
            let mut new_connection = connection.clone();

            new_connection.insert(computer);

            network.insert(new_connection);
        }
    }

    network
}

fn part_one(puzzle: &str) -> usize {
    let connections = parse_connections(puzzle);
    let network = build_network(connections);

    network
        .iter()
        .filter(|connection| connection.len() == 3)
        .filter(|connection| connection.iter().any(|computer| computer.starts_with('t')))
        .count()
}

fn part_two(puzzle: &str) -> String {
    let connections = parse_connections(puzzle);
    let mut network = build_network(connections);

    let mut length = 3;

    while network.iter().any(|connection| connection.len() >= length) {
        println!("max-length: {}", length);
        network = build_network(
            network
                .into_iter()
                .filter(|connection| connection.len() > length - 1)
                .collect(),
        );
        length += 1;
    }

    let largest_connection = network.iter().max_by(|a, b| a.len().cmp(&b.len())).unwrap();

    largest_connection
        .iter()
        .cloned()
        .collect::<Vec<_>>()
        .join(",")
}

fn main() {
    let input = include_str!("../resources/input");

    println!("Part one answer: {}", part_one(input));
    println!("Part two answer: {}", part_two(input));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        assert_eq!(part_one(include_str!("../resources/example")), 7);
    }

    #[test]
    fn test_part_two() {
        assert_eq!(
            part_two(include_str!("../resources/example")),
            "co,de,ka,ta"
        );
    }
}
