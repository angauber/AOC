use std::collections::{BTreeSet, HashSet};

type Computer = String;
type Connection = BTreeSet<Computer>;

fn parse_connections(puzzle: &str) -> Vec<Connection> {
    puzzle
        .lines()
        .map(|connection| connection.split_once('-').unwrap())
        .map(|(a, b)| BTreeSet::from([a.to_string(), b.to_string()]))
        .collect()
}

fn connected(connections: &Vec<Connection>, computer: &Computer) -> Connection {
    connections
        .iter()
        .filter(|connection| connection.contains(computer))
        .flatten()
        .cloned()
        .collect()
}

fn part_one(puzzle: &str) -> usize {
    let connections = parse_connections(puzzle);
    let mut new_connections: BTreeSet<Connection> = BTreeSet::new();

    //    let mut network: HashSet<Connection> = HashSet::new();

    // for each connections between n computers
    // find all computers m that are connected to all n
    // for all of them form a new connection (n, m)
    for connection in connections.clone() {
        let connected: Vec<Connection> = connection
            .iter()
            .map(|computer| connected(&connections, computer))
            .collect();

        //        println!("connection: {:?} -> {:?}", connection, connected);

        let new_connection: Connection = connected
            .into_iter()
            .reduce(|connection, connected| connection.intersection(&connected).cloned().collect())
            .unwrap()
            .into_iter()
            .collect();

        new_connections.insert(new_connection);
        //        let stringified = new_connection.

        //      network.insert(new_connection);
    }

    new_connections
        .iter()
        .filter(|connection| connection.len() >= 3)
        .filter(|connection| connection.iter().any(|computer| computer.starts_with('t')))
        .inspect(|connection| println!("connection: {:?}", connection))
        .count()
}

fn main() {
    let input = include_str!("../resources/input");

    println!("Part one answer: {:?}", part_one(input));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        assert_eq!(part_one(include_str!("../resources/example")), 7);
    }
}
