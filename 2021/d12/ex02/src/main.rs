use std::env;
use std::fs;
use std::collections::HashMap;
use itertools::Itertools;

type Graph = HashMap<String, Vec<String>>;

fn count_paths(graph: &Graph, position: String, mut history: Vec<String>) -> usize
{
    history.push(position.clone());

    if position == "end" {
//        println!("{}", history.join(","));
        return 1;
    }

    let duplicates: Vec<String> = history.clone()
        .into_iter()
        .duplicates()
        .filter(|node| node != "start" && node.chars().next().unwrap().is_lowercase())
        .collect();


    let neighbours: Vec<String> = graph[&position].clone()
        .into_iter()
        .filter(|node| node.chars().next().unwrap().is_uppercase() || (node != "start" && (duplicates.len() == 0 || !history.contains(node))))
        .collect();

    if neighbours.len() == 0 {
        return 0;
    }


    neighbours.into_iter().map(|node| count_paths(graph, node, history.clone())).sum()
}

fn ex(file: String) -> usize {
    let mut graph: Graph = Graph::new();

    for line in file.lines() {
        let rooms: Vec<&str> = line.split('-').collect();
        
        graph.entry(rooms[0].to_string()).or_insert(Vec::new()).push(rooms[1].to_string());
        graph.entry(rooms[1].to_string()).or_insert(Vec::new()).push(rooms[0].to_string());
    }

    count_paths(&graph, String::from("start"), Vec::new())
}

fn main() {
    let args: Vec<String> = env::args().collect();

    match args.len() {
        2 => println!("{}", ex(fs::read_to_string(&args[1]).expect("Something went wrong reading the file"))),
        _ => println!("Missing input file !"),
    }
}
