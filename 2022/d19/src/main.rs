use strum::IntoEnumIterator;
use strum_macros::EnumIter;

#[derive(Clone, Debug)]
struct Blueprint {
    ore_robot: usize,
    clay_robot: usize,
    obsidian_robot: (usize, usize),// ore, clay
    geode_robot: (usize, usize),//ore, obsidian
}

#[derive(EnumIter)]
enum Resource {
    Ore,
    Clay,
    Obsidian,
    Geode,
}

#[derive(Clone)]
struct GeodeOpener {
    blueprint: Blueprint,
    minutes_left: usize,
    ore_robots: usize,
    clay_robots: usize,
    obsidian_robots: usize,
    geode_robots: usize,
    ore_count: usize,
    clay_count: usize,
    obsidian_count: usize,
    geode_count: usize,
}

impl GeodeOpener {
    fn new(blueprint: Blueprint) -> Self {
        GeodeOpener {
            blueprint,
            ore_robots: 1,
            clay_robots: 0,
            obsidian_robots: 0,
            geode_robots: 0,
            ore_count: 0,
            clay_count: 0,
            obsidian_count: 0,
            geode_count: 0,
            minutes_left: 24,
        }
    }

    fn maximum_openable_geodes(&mut self) -> usize {
        if self.minutes_left == 0 {
            return self.geode_count;
        }

        self.ore_count += self.ore_robots;
        self.clay_count += self.clay_robots;
        self.obsidian_count += self.obsidian_robots;
        self.geode_count += self.geode_robots;

        self.next_rounds().into_iter().map(|mut round| round.maximum_openable_geodes()).max().unwrap()
    }

    fn next_rounds(&self) -> Vec<Self> {
        let mut next_rounds = vec![];

        let mut next_round = self.clone();

        next_round.minutes_left -= 1;

        // not building any robot
        next_rounds.push(next_round.clone());

        // building each possible robot
        for next_round_robot in Resource::iter().filter_map(|robot_to_build| next_round.clone().build_robot(robot_to_build)) {
            next_rounds.push(next_round_robot);
        }
        
        next_rounds
    }

    fn build_robot(&mut self, robot: Resource) -> Option<Self> {
        None
    }
}

fn parse_blueprint(blueprint: &str) -> Blueprint {
    let mut nbs = blueprint.split_whitespace().filter_map(|nb| nb.parse::<usize>().ok());

    Blueprint {
        ore_robot: nbs.next().unwrap(),
        clay_robot: nbs.next().unwrap(),
        obsidian_robot: (nbs.next().unwrap(), nbs.next().unwrap()),
        geode_robot: (nbs.next().unwrap(), nbs.next().unwrap()),
    }
}

fn part_one(file: &str) -> usize {
    let blueprints: Vec<Blueprint> = file.lines().map(|line| parse_blueprint(line)).collect();

    println!("bps: {:?}", blueprints);

    blueprints.into_iter().map(|blueprint| GeodeOpener::new(blueprint).maximum_openable_geodes()).max().unwrap()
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
        assert_eq!(part_one(input), 0);
    }

    #[test]
    fn test_part_two() {
        let input = include_str!("../resources/example");
        assert_eq!(part_two(input), 0);
    }
}
