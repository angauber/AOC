#[derive(Clone, Debug)]
struct Blueprint {
    ore_robot: usize,
    clay_robot: usize,
    obsidian_robot: (usize, usize), // ore, clay
    geode_robot: (usize, usize),    //ore, obsidian
}

impl Blueprint {
    fn max_ore_robots(&self) -> usize {
        [
            self.ore_robot,
            self.clay_robot,
            self.obsidian_robot.0,
            self.geode_robot.0,
        ]
        .into_iter()
        .max()
        .unwrap()
    }

    fn max_clay_robots(&self) -> usize {
        self.obsidian_robot.1
    }

    fn max_obsidian_robots(&self) -> usize {
        self.geode_robot.1
    }
}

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
    fn new(blueprint: Blueprint, minutes: usize) -> Self {
        GeodeOpener {
            blueprint,
            minutes_left: minutes,
            ore_robots: 1,
            clay_robots: 0,
            obsidian_robots: 0,
            geode_robots: 0,
            ore_count: 0,
            clay_count: 0,
            obsidian_count: 0,
            geode_count: 0,
        }
    }

    fn maximum_openable_geodes(&mut self) -> usize {
        if self.minutes_left == 0 {
            return self.geode_count;
        }

        self.next_rounds()
            .into_iter()
            .map(|mut round| round.maximum_openable_geodes())
            .max()
            .unwrap()
    }

    fn next_rounds(&self) -> Vec<Self> {
        let mut next_rounds = vec![];

        let mut next_round = self.clone();

        next_round.minutes_left -= 1;

        // if we can build a geode, there is no point in not doing so...
        if let Some(next_round_geode) = next_round.clone().build_robot(Resource::Geode) {
            next_rounds.push(next_round_geode);
            return next_rounds;
        }

        // not building any robot
        let mut passed_round = next_round.clone();
        passed_round.collect();
        next_rounds.push(passed_round);

        // building each possible robot when needed
        let robots = [Resource::Ore, Resource::Clay, Resource::Obsidian]
            .into_iter()
            .filter_map(|robot_to_build| next_round.clone().build_robot(robot_to_build));

        for next_round_robot in robots {
            next_rounds.push(next_round_robot);
        }

        next_rounds
    }

    fn build_robot(self, robot: Resource) -> Option<Self> {
        match robot {
            Resource::Ore => self.build_ore_robot(),
            Resource::Clay => self.build_clay_robot(),
            Resource::Obsidian => self.build_obsidian_robot(),
            Resource::Geode => self.build_geode_robot(),
        }
    }

    fn collect(&mut self) {
        self.ore_count += self.ore_robots;
        self.clay_count += self.clay_robots;
        self.obsidian_count += self.obsidian_robots;
        self.geode_count += self.geode_robots;
    }

    fn build_ore_robot(mut self) -> Option<Self> {
        if self.ore_robots >= self.blueprint.max_ore_robots() {
            return None;
        }

        let needed_ore = self.blueprint.ore_robot;

        if self.ore_count < needed_ore {
            return None;
        }

        self.ore_count -= needed_ore;

        self.collect();

        self.ore_robots += 1;

        Some(self)
    }

    fn build_clay_robot(mut self) -> Option<Self> {
        if self.clay_robots >= self.blueprint.max_clay_robots() {
            return None;
        }

        let needed_ore = self.blueprint.clay_robot;

        if self.ore_count < needed_ore {
            return None;
        }

        self.ore_count -= needed_ore;

        self.collect();

        self.clay_robots += 1;

        Some(self)
    }

    fn build_obsidian_robot(mut self) -> Option<Self> {
        if self.obsidian_robots >= self.blueprint.max_obsidian_robots() {
            return None;
        }

        let (needed_ore, needed_clay) = self.blueprint.obsidian_robot;

        if self.ore_count < needed_ore || self.clay_count < needed_clay {
            return None;
        }

        self.ore_count -= needed_ore;
        self.clay_count -= needed_clay;

        self.collect();

        self.obsidian_robots += 1;

        Some(self)
    }

    fn build_geode_robot(mut self) -> Option<Self> {
        let (needed_ore, needed_obsidian) = self.blueprint.geode_robot;

        if self.ore_count < needed_ore || self.obsidian_count < needed_obsidian {
            return None;
        }

        self.ore_count -= needed_ore;
        self.obsidian_count -= needed_obsidian;

        self.collect();

        self.geode_robots += 1;

        Some(self)
    }
}

fn parse_blueprint(blueprint: &str) -> Blueprint {
    let mut nbs = blueprint
        .split_whitespace()
        .filter_map(|nb| nb.parse::<usize>().ok());

    Blueprint {
        ore_robot: nbs.next().unwrap(),
        clay_robot: nbs.next().unwrap(),
        obsidian_robot: (nbs.next().unwrap(), nbs.next().unwrap()),
        geode_robot: (nbs.next().unwrap(), nbs.next().unwrap()),
    }
}

fn part_one(file: &str) -> usize {
    let blueprints: Vec<Blueprint> = file.lines().map(|line| parse_blueprint(line)).collect();

    blueprints
        .into_iter()
        .enumerate()
        .map(|(index, blueprint)| {
            let maximum_openable_geodes = GeodeOpener::new(blueprint, 24).maximum_openable_geodes();

            println!("iter: {} => max: {}", index, maximum_openable_geodes);

            (index + 1) * maximum_openable_geodes
        })
        .sum()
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
        assert_eq!(part_one(input), 33);
    }

    #[test]
    fn test_part_two() {
        let input = include_str!("../resources/example");
        assert_eq!(part_two(input), 0);
    }
}
