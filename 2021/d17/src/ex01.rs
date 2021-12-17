use std::env;
use std::fs;

#[derive(Debug)]
struct Target {
    min_x: isize,
    max_x: isize,
    min_y: isize,
    max_y: isize,
}

struct Probe {
    x_position: isize,
    y_position: isize,
    x_velocity: isize,
    y_velocity: isize,
    highest_point: isize,
}

fn launch_probe(probe: &mut Probe, target: &Target) -> Option<isize> {
    if probe.y_position < target.min_y {
        return None;
    }

    if probe.x_position >= target.min_x && probe.x_position <= target.max_x && probe.y_position <= target.max_y {
        return Some(probe.highest_point);
    }

    probe.x_position += probe.x_velocity;
    probe.y_position += probe.y_velocity;
    probe.x_velocity += match probe.x_velocity {
        velocity if velocity > 0 => -1,
        velocity if velocity < 0 => 1,
        _ => 0,
    };
    probe.y_velocity -= 1;

    if probe.y_position > probe.highest_point {
        probe.highest_point = probe.y_position;
    }

    return launch_probe(probe, target);
}

fn ex(file: String) -> isize {
    let (left, right) = file.trim().split_once(", ").unwrap();
    let (min_x, max_x) = left.split_once('=').unwrap().1.split_once("..").unwrap();
    let (min_y, max_y) = right.split_once('=').unwrap().1.split_once("..").unwrap();

    let target = Target {
        min_x: min_x.parse().unwrap(),
        max_x: max_x.parse().unwrap(),
        min_y: min_y.parse().unwrap(),
        max_y: max_y.parse().unwrap(),
    };

    let mut highest_point: Option<isize> = None;

    for x in 1..target.max_x {
        for y in 0..1000 { // compute this
            if let Some(height) = launch_probe(&mut Probe {
                x_position: 0,
                y_position: 0,
                x_velocity: x,
                y_velocity: y,
                highest_point: 0
            }, &target) {
                if highest_point.is_none() || height > highest_point.unwrap() {
                    println!("New highest point reached ! {} {} => {}", x, y, height);
                    highest_point = Some(height);
                }
           }
        }
    }

    highest_point.unwrap()
}

fn main() {
    let args: Vec<String> = env::args().collect();

    match args.len() {
        2 => println!("{}", ex(fs::read_to_string(&args[1]).expect("Something went wrong reading the file"))),
        _ => println!("Missing input file !"),
    }
}
