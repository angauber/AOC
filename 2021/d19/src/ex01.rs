use std::env;
use std::fs;
use std::iter::FromIterator;
use std::collections::{HashMap,HashSet};

type Matrix = [[isize;3];3];

#[derive(Hash, Eq, PartialEq, Debug, Clone)]
struct Point {
    x: isize,
    y: isize,
    z: isize,
}

impl Point {
    fn new(x: isize, y: isize, z: isize) -> Point {
        Point {
            x: x,
            y: y,
            z: z,
        }
    }

    fn distance(&self, p: &Point) -> usize {
        ((p.x - self.x).abs() + (p.y - self.y).abs() + (p.z - self.z).abs()) as usize
    }

    fn diff(&self, p: &Point) -> Point {
        Point {
            x: p.x - self.x,
            y: p.y - self.y,
            z: p.z - self.z,
        }
    }

    fn multiply(&self, m: &Matrix) -> Point {
        Point {
            x: self.x * m[0][0] + self.y * m[1][0] + self.z * m[2][0],
            y: self.x * m[0][1] + self.y * m[1][1] + self.z * m[2][1],
            z: self.x * m[0][2] + self.y * m[1][2] + self.z * m[2][2],
        }
    }
}

fn print_points(points: &Vec<Point>) {
    points.iter().for_each(|p| println!("{:?}", p));
}

fn cube_permutations() -> [Matrix;24] {
    [[[1, 0, 0], [0, 1, 0], [0, 0, 1]], [[1, 0, 0], [0, 0, -1], [0, 1, 0]], [[1, 0, 0], [0, -1, 0], [0, 0, -1]], [[1, 0, 0], [0, 0, 1], [0, -1, 0]], [[0, -1, 0], [1, 0, 0], [0, 0, 1]], [[0, 0, 1], [1, 0, 0], [0, 1, 0]], [[0, 1, 0], [1, 0, 0], [0, 0, -1]], [[0, 0, -1], [1, 0, 0], [0, -1, 0]], [[-1, 0, 0], [0, -1, 0], [0, 0, 1]], [[-1, 0, 0], [0, 0, -1], [0, -1, 0]], [[-1, 0, 0], [0, 1, 0], [0, 0, -1]], [[-1, 0, 0], [0, 0, 1], [0, 1, 0]], [[0, 1, 0], [-1, 0, 0], [0, 0, 1]], [[0, 0, 1], [-1, 0, 0], [0, -1, 0]], [[0, -1, 0], [-1, 0, 0], [0, 0, -1]], [[0, 0, -1], [-1, 0, 0], [0, 1, 0]], [[0, 0, -1], [0, 1, 0], [1, 0, 0]], [[0, 1, 0], [0, 0, 1], [1, 0, 0]], [[0, 0, 1], [0, -1, 0], [1, 0, 0]], [[0, -1, 0], [0, 0, -1], [1, 0, 0]], [[0, 0, -1], [0, -1, 0], [-1, 0, 0]], [[0, -1, 0], [0, 0, 1], [-1, 0, 0]], [[0, 0, 1], [0, 1, 0], [-1, 0, 0]], [[0, 1, 0], [0, 0, -1], [-1, 0, 0]]]
}

fn scan_overlap(a: &Vec<Point>, b: &Vec<Point>) -> Option<Vec<Point>> {
    for permutation in cube_permutations() {
        let mut distance: HashMap<Point, Vec<(Point, Point)>> = HashMap::new();

        for pa in a {
            for pb in b {
                let translated_point = pb.multiply(&permutation);

                distance.entry(translated_point.diff(pa))
                    .or_insert(Vec::new())
                    .push((Point::new(pa.x, pa.y, pa.z), Point::new(pb.x, pb.y, pb.z)));
            }
        }


        let (scanner, beacons) = distance.iter()
            .max_by(|a, b| a.1.len().cmp(&b.1.len()))
            .unwrap();

        if beacons.len() >= 12 {
            println!("Scanner Position: {:?}", scanner);
            println!("Got {} matches with permutation {:?}", beacons.len(), permutation);

            return Some(b.iter()
                        .map(|p| p.multiply(&permutation))
                        .map(|p| Point {
                            x: scanner.x + p.x,
                            y: scanner.y + p.y,
                            z: scanner.z + p.z,
                        })
                        .collect()
                       );
        }
    }

    None
}

fn ex(file: String) -> usize {
    let scanners: Vec<Vec<Point>> = file.split("\n\n")
        .map(|scanner|
             scanner.lines()
             .skip(1)
             .map(|point| point.split(','))
             .map(|mut point| Point {
                 x: point.next().unwrap().parse().unwrap(),
                 y: point.next().unwrap().parse().unwrap(),
                 z: point.next().unwrap().parse().unwrap(),
             })
             .collect()
            )
        .collect();

    let referenced_beacons = scanners.iter().map(|beacons| beacons.len()).sum();

    let mut beacons: HashSet<Point> = HashSet::from_iter(scanners[0].iter().cloned());
    let mut located_scanners: HashMap<&Point, Point> = HashMap::new();

    for beacon in &scanners[0] {
        located_scanners.insert(beacon, beacon.clone());
    }

    while located_scanners.len() != referenced_beacons {
        for unlocated in &scanners {
            if unlocated.iter().filter(|b| located_scanners.contains_key(b)).count() == 0 {
                if let Some(found_beacons) = scan_overlap(&located_scanners.values().cloned().collect(), unlocated) {
                    for n in 0..unlocated.len() {
                        beacons.insert(found_beacons[n].clone());
                        located_scanners.insert(&unlocated[n], found_beacons[n].clone());
                    }
                }
            }
        }
    }

    beacons.len()
}

fn main() {
    let args: Vec<String> = env::args().collect();

    match args.len() {
        2 => println!("\nResult: {}", ex(fs::read_to_string(&args[1]).expect("Something went wrong reading the file"))),
        _ => println!("Missing input file !"),
    }
}
