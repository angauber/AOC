use itertools::Itertools;
use std::{collections::HashMap, fmt::format};

#[derive(Debug, Clone)]
struct Valve {
    name: String,
    flow_rate: usize,
    opened: bool,
}

#[derive(Clone, Debug)]
struct Volcano {
    valves: Vec<Valve>,
    tunnels: HashMap<&'static str, Vec<&'static str>>,
    minutes_left: usize,
    pressure: usize,
    history: Vec<String>,
}

impl Volcano {
    fn solve(&mut self) -> usize {
        // Basic DFS will take way too long, we need to reduce the search space.
        // An idea could be to generate all possible ordering of all the non zero valves
        // Find the score we would get for each of those ordering
        // And keep the maximum
        // That way we wouldn't have to brutfirce everything but only all the possible "paths"

        // The possible permutations with n=15 is 1 307 674 368 000
        // For this to work we would need a way to find the shortest path to each valve we are
        // interested in.

        // Step 1. generate all possible ordering
        let interesting_valves = self.valves.iter().filter(|valve| valve.flow_rate > 0);
        let possible_permutations = interesting_valves
            .clone()
            .permutations(interesting_valves.count());

        println!(
            "valves: {}, possible_permutations: {}",
            self.valves
                .iter()
                .filter(|valve| valve.flow_rate > 0)
                .count(),
            possible_permutations.count()
        );

        //        self.max_pressure("AA")
        0
    }

    fn max_pressure(&self, valve_name: &str) -> usize {
        let mut outcomes = vec![];

        if self.pressure > 1651 {
            println!(
                "volcano - minutes left: {}, pressure: {}, opened valves: {}",
                self.minutes_left,
                self.pressure,
                self.valves.iter().filter(|valve| valve.opened).count()
            );

            println!("history: {:?}", self.history);

            panic!("aborting...");
        }

        if self.minutes_left == 0 {
            return self.pressure;
        }

        if self
            .valves
            .iter()
            .filter(|v| v.flow_rate > 0 && !v.opened)
            .count()
            == 0
        {
            println!(
                "prunning with ml {} because all valves are opened",
                self.minutes_left
            );
            return self.pressure;
        }

        let valve = self.valves.iter().find(|v| v.name == valve_name).unwrap();

        // only open the valve if it has not already been opened in that order ?
        if !valve.opened && valve.flow_rate > 0 {
            // opening the valve
            let mut new_volcano = self.clone();

            new_volcano
                .valves
                .iter_mut()
                .find(|v| v.name == valve.name)
                .unwrap()
                .opened = true;

            new_volcano.minutes_left -= 1;
            new_volcano.pressure += valve.flow_rate * new_volcano.minutes_left;
            new_volcano
                .history
                .push(format!("opening valve {}", valve.name));

            outcomes.push(new_volcano.max_pressure(valve_name));
        }

        // only visit each tunnel if they gt you closer to a closed non zero flow valve
        for tunnel in self.tunnels[&valve.name[..]].iter() {
            // visiting each tunnel
            let mut new_volcano = self.clone();

            new_volcano.minutes_left -= 1;
            new_volcano
                .history
                .push(format!("moving to {}", tunnel.to_string()));

            outcomes.push(new_volcano.max_pressure(*tunnel));
        }

        outcomes.into_iter().max().unwrap()
    }
}

// TODO make this shit better with only one loop, unzip maybe ?
fn parse_scan_results(scan_result: &str) -> (Vec<Valve>, HashMap<&str, Vec<&str>>) {
    let valves = scan_result
        .lines()
        .map(|line| {
            let (valve, _) = line.split_once(";").unwrap();

            Valve {
                name: valve[6..=7].to_string(),
                flow_rate: valve.split_once('=').unwrap().1.parse().unwrap(),
                opened: false,
            }
        })
        .collect();

    let tunnels = scan_result
        .lines()
        .map(|line| {
            let (valve, tunnels) = line.split_once(";").unwrap();

            (
                &valve[6..=7],
                tunnels
                    .split_whitespace()
                    .map(|valve| &valve[0..2])
                    .filter(|v| v.to_uppercase().eq(v))
                    .collect::<Vec<&str>>(),
            )
        })
        .collect();

    (valves, tunnels)
}

fn part_one(file: &'static str) -> usize {
    let (valves, tunnels) = parse_scan_results(file);

    println!("valves: {:#?}", valves);
    println!("tunnels: {:#?}", tunnels);

    let mut volcano = Volcano {
        valves,
        tunnels,
        minutes_left: 30,
        pressure: 0,
        history: vec![],
    };

    volcano.solve()
}

fn part_two(file: &str) -> usize {
    0
}

fn main() {
    let input = include_str!("../resources/input");

    println!("Part one answer: {:?}", part_one(input));
    println!("Part two answer: {:?}", part_two(input));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let input = include_str!("../resources/example");
        assert_eq!(part_one(input), 1651);
    }

    #[test]
    fn test_part_two() {
        let input = include_str!("../resources/example");
        assert_eq!(part_two(input), 0);
    }
}
