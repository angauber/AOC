use std::env;
use std::fs;

#[derive(Debug)]
struct SnailTree {
    value: Option<usize>,
    index: Option<usize>,
    left: Option<Box<SnailTree>>,
    right: Option<Box<SnailTree>>,
}

fn first_digit(side: &str) -> usize {
    match side.chars().find(|c| c.is_digit(10)) {
        Some(c) => c.to_digit(10).unwrap() as usize,
        None => panic!("Could not find a valid digit in `{}`", side),
    }
}

fn  split_sides(side: &str) -> Option<(&str, &str)> {
    if side.chars().count() < 3 {
        return None;
    }

    if side.matches(',').count() == 1 {
        let splits = side.split_once(',').unwrap();

        return Some((&splits.0[1..], &splits.1[..splits.1.len() - 1]));
    }

    let mut bracket_count: usize = 0;

    for i in 1..side.chars().count()-1 {
        if bracket_count == 0 && side.chars().nth(i).unwrap() == ',' {
            let splits = side.split_at(i);

            return Some((&splits.0[1..], &splits.1[1..&splits.1.len() - 1]));
        }

        bracket_count = match side.chars().nth(i).unwrap() {
            '[' => bracket_count + 1,
            ']' => bracket_count - 1,
            _ => bracket_count,
        }
    }

    None
}

fn fill_tree(sides: (&str, &str)) -> SnailTree {
    SnailTree {
        value: None,
        index: None,
        left: Some(Box::new(match split_sides(sides.0) {
            Some(split) => fill_tree(split),
            None => SnailTree {
                value: Some(first_digit(sides.0)),
                index: None,
                left: None,
                right: None,
            },
        })),
        right: Some(Box::new(match split_sides(sides.1) {
            Some(split) => fill_tree(split),
            None => SnailTree {
                value: Some(first_digit(sides.1)),
                index: None,
                left: None,
                right: None,
            },
        })),
    }
}

// DFS carwling
unsafe fn index_tree(root: &mut SnailTree, reindex: bool) {
    static mut INDEX: usize = 0;

    if reindex {
        INDEX = 0;
    }

    if root.value.is_some() {
        root.index = Some(INDEX);
        INDEX += 1;
    }

    if root.left.is_some() {
        index_tree(root.left.as_mut().unwrap(), false);
    }

    if root.right.is_some() {
        index_tree(root.right.as_mut().unwrap(), false);
    }
}

fn debug_tree(root: &SnailTree) {
    if root.value.is_some() {
        print!("{} ", root.value.unwrap());
    }

    if root.left.is_some() {
        debug_tree(root.left.as_ref().unwrap());
    }

    if root.right.is_some() {
        debug_tree(root.right.as_ref().unwrap());
    }
}

// returns indices followed by values
fn explode(root: &mut SnailTree, depth: usize) -> Option<((usize, usize), (usize, usize))> {
    let left_value: Option<(usize, usize)> = match &root.left {
        Some(node) if node.value.is_some() => Some((node.index.unwrap(), node.value.unwrap())),
        _ => None,
    };
    let right_value: Option<(usize, usize)> = match &root.right {
        Some(node) if node.value.is_some() => Some((node.index.unwrap(), node.value.unwrap())),
        _ => None,
    };

    if depth >= 5 && left_value.is_some() && right_value.is_some() {
        root.left = None;
        root.right = None;
        root.value = Some(0);

        return Some((left_value.unwrap(), right_value.unwrap()));
    }

    if root.left.is_some() {
        let left = explode(&mut *root.left.as_mut().unwrap(), depth + 1);

        if left.is_some() {
            return left;
        }
    }

    if root.right.is_some() {
        let right = explode(&mut root.right.as_mut().unwrap(), depth + 1);

        if right.is_some() {
            return right;
        }
    }

    None
}

fn apply_explosion(root: &mut SnailTree, indices: ((usize, usize), (usize, usize))) {
    let left = indices.0;
    let right = indices.1;

    if left.0 > 0 && root.index.is_some() && root.index.unwrap() == left.0 - 1 {
        root.value = Some(root.value.unwrap() + left.1);
    }

    if root.index.is_some() && root.index.unwrap() == right.0 + 1 {
        root.value = Some(root.value.unwrap() + right.1);
    }

    if root.left.is_some() {
        apply_explosion(root.left.as_mut().unwrap(), indices);
    }

    if root.right.is_some() {
        apply_explosion(root.right.as_mut().unwrap(), indices);
    }
}

fn split_value(v: usize) -> (usize, usize) {
    (v / 2, (v / 2) + v % 2)
}

fn split(root: &mut SnailTree) -> bool {
    if root.value.is_some() && root.value.unwrap() >= 10 {
        let (left, right) = split_value(root.value.unwrap());

        root.value = None;
        root.index = None;
        root.left = Some(Box::new(SnailTree {
            value: Some(left),
            left: None,
            right: None,
            index: None,
        }));
        root.right = Some(Box::new(SnailTree {
            value: Some(right),
            left: None,
            right: None,
            index: None,
        }));

        return true;
    }

    if root.left.is_some() {
        let left = split(root.left.as_mut().unwrap());

        if left {
            return true;
        }
    }

    if root.right.is_some() {
        let right = split(root.right.as_mut().unwrap());

        if right {
            return true;
        }
    }


    false
}


fn reduce_tree(root: &mut SnailTree) {
    let explosion = explode(root, 1);

    if explosion.is_some() {
        apply_explosion(root, explosion.unwrap());
    } else if !split(root) {
        return
    }
    
    unsafe {
        index_tree(root, true);
    }
    reduce_tree(root);
}

fn compute_magnitude(root: &SnailTree) -> usize {
    if let Some(value) = root.value {
        return value;
    }

    let left = match &root.left {
        Some(node) => compute_magnitude(&node),
        None => 0,
    };

    let right = match &root.right {
        Some(node) => compute_magnitude(&node),
        None => 0,
    };

    3 * left + 2 * right
}

fn add_numbers(a: &str, b: &str) -> SnailTree {
    let mut root = SnailTree {
        index: None,
        value: None,
        left: Some(Box::new(fill_tree(split_sides(a).unwrap()))),
        right: Some(Box::new(fill_tree(split_sides(b).unwrap()))),
    };

    unsafe {
        index_tree(&mut root, true);
    }
    reduce_tree(&mut root);

    root
}

fn ex(numbers: String) -> usize {
    let mut best_magnitude: Option<usize> = None;
    let numbers: Vec<&str> = numbers.lines().collect();

    for i in 0..numbers.len() {
        for j in 0..numbers.len() {
            if i == j {
                continue;
            }
            
            let addition = add_numbers(numbers[i], numbers[j]);
            let magnitude = compute_magnitude(&addition);

            if best_magnitude.is_none() || magnitude > best_magnitude.unwrap() {
                best_magnitude = Some(magnitude);
            }
        }
    }

    match best_magnitude {
        Some(m) => m,
        None => panic!("No magnitude found"),
    }
}

fn main() {
    let args: Vec<String> = env::args().collect();

    match args.len() {
        2 => println!("{}", ex(fs::read_to_string(&args[1]).unwrap())),
        _ => println!("Missing file argument!"),
    }
}
