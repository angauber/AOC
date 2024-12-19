use std::collections::{HashMap, LinkedList};

#[derive(Default,Debug)]
struct Trie {
    is_token: bool,
    tries: HashMap<char, Trie>,
}

impl Trie {
    pub fn add_token(&mut self, token: &str) {
        let mut root = self;

        for (index, character) in token.chars().enumerate() {
            root = root.tries.entry(character).or_insert(Trie::from_token(&token[index + 1..]));
        }

        root.is_token = true
    }

    pub fn from_token(token: &str) -> Trie {
        let mut trie = Trie::default();

        trie.is_token = true;

        for character in token.chars().rev() {
            let mut new_trie = Trie::default();

            new_trie.tries.insert(character, trie);

            trie = new_trie;
        }

        trie
    }

    pub fn contains_prefix(&self, prefix: &str) -> bool
    {
        let mut head = self;

        for character in prefix.chars() {
            let Some(new_head) = head.tries.get(&character) else {
                return false;
            };

            head = new_head;
        }

        return true;
    }

    pub fn contains_token(&self, token: &str) -> bool
    {
        let mut head = self;

        for character in token.chars() {
            let Some(new_head) = head.tries.get(&character) else {
                return false;
            };

            head = new_head;
        }

        return head.is_token;
    }
}

fn parse_puzzle(puzzle: &str) -> (Trie, Vec<String>) {
    let mut towels = Trie::default();
    let (patterns, designs) = puzzle.split_once("\n\n").unwrap();

    for towel in patterns.split(", ") {
        towels.add_token(towel);
    }

    (towels, designs.lines().map(|design| design.to_string()).collect())
}

fn is_valid_towel_design(towels: &Trie, design: &str, prefix: &str) -> bool {
    println!("prefix: `{}` | design: `{}`", prefix, design);
    
    if design.is_empty() && prefix.is_empty() {
        return true;
    }

    if !towels.contains_prefix(prefix) {
        return false;
    }

    // this branching is very costly
    if !prefix.is_empty() && towels.contains_token(prefix) {
        if is_valid_towel_design(towels, design, "") {
            return true;
        }
    }

    if design.is_empty() {
        return false;
    }

    let mut new_prefix = prefix.to_string();
    
    new_prefix.push(design.chars().next().unwrap());
    
//    println!("prefix: `{}` | design: `{}`", new_prefix, &design[1..]);
    
    is_valid_towel_design(towels, &design[1..], &new_prefix)
}

fn part_one(file: &str) -> usize {
    let (towels, designs) = parse_puzzle(file);

//    println!("towels: {:?}", towels);
//    println!("designs: {:?}", designs);

    // answer < 400

    let mut valid = 0;

    for design in designs {
        println!("testing design {}", design);
        if is_valid_towel_design(&towels, &design, "") {
            valid += 1;
        }
    }

//    designs.into_iter().filter(|design| is_valid_towel_design(&towels, design, "")).count()

    valid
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
        assert_eq!(part_one(input), 6);
    }

    #[test]
    fn test_part_two() {
        let input = include_str!("../resources/example");
        assert_eq!(part_two(input), 0);
    }
}
