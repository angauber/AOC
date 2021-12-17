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
}

fn probe_hit(probe: &mut Probe, target: &Target) -> bool {
    if probe.y_position < target.min_y {
        return false;
    }

    if probe.x_position >= target.min_x && probe.x_position <= target.max_x && probe.y_position <= target.max_y {
        return true;
    }

    probe.x_position += probe.x_velocity;
    probe.y_position += probe.y_velocity;
    probe.x_velocity += match probe.x_velocity {
        velocity if velocity > 0 => -1,
        velocity if velocity < 0 => 1,
        _ => 0,
    };
    probe.y_velocity -= 1;

    probe_hit(probe, target)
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

    let mut hits = 0;

    println!("{:?}", target);

    for x in 1..(target.max_x + 1) {
        for y in (target.min_y - 1)..1000 { // compute this max value somehow ?
            if probe_hit(&mut Probe {
                x_position: 0,
                y_position: 0,
                x_velocity: x,
                y_velocity: y,
            }, &target) {
                hits += 1;
                println!("Target hit ! {} {}", x, y);
           }
        }
    }

    hits
}

fn main() {
    let args: Vec<String> = env::args().collect();

    match args.len() {
        2 => println!("{}", ex(fs::read_to_string(&args[1]).expect("Something went wrong reading the file"))),
        _ => println!("Missing input file !"),
    }
}
