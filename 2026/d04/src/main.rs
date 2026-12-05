use std::collections::HashSet;
use std::collections::VecDeque;

fn barcode_colors(barcode: &str) -> Vec<String> {
    let set: HashSet<String> = barcode
        .chars()
        .filter(|color| *color != '?')
        .map(|c| c.to_string())
        .collect();

    set.into_iter().collect()
}

fn pattern_match_barcode(pattern: String, barcode: &str) -> bool {
    let mut pattern_iterator = pattern.chars().cycle();

    for c in barcode.chars() {
        let pattern_character = pattern_iterator.next().unwrap();

        if c != '?' && c != pattern_character {
            return false;
        }
    }

    true
}

fn minimum_pattern_length(barcode: &str) -> usize {
    let colors = barcode_colors(barcode);
    let mut queue: VecDeque<String> = VecDeque::from(colors.clone());

    println!("Searching a pattern for barcode {}", barcode);

    // barcode only contains wildcards
    if queue.is_empty() {
        return 1;
    }

    while let Some(pattern) = queue.pop_front() {
        if pattern_match_barcode(pattern.clone(), barcode) {
            println!("found pattern {:?}", pattern);

            return pattern.len();
        }

        let neighbours: Vec<String> = colors
            .clone()
            .into_iter()
            .map(|color| [pattern.clone(), color].join(""))
            .collect();

        for neighbour in neighbours {
            queue.push_back(neighbour);
        }

        if pattern.len() > barcode.len() {
            break;
        }
    }

    0
}

fn part_one(file: &str) -> usize {
    file.lines().map(minimum_pattern_length).sum()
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
        assert_eq!(part_one("rgbrgbrgbr"), 3);
        assert_eq!(part_one("?rv"), 2);
        assert_eq!(part_one("o??v???y"), 5);
        assert_eq!(part_one("??bg?v??"), 4);
        assert_eq!(part_one("??b?????"), 1);
    }
}
