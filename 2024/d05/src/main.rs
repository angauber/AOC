use std::cmp::Ordering;

type Rule = (usize, usize);
type Update = Vec<usize>;

fn parse_puzzle(file: &str) -> (Vec<Rule>, Vec<Update>) {
    let (rules, updates) = file.split_once("\n\n").expect("Puzzle is expetcted to have both rules and updates");

    (parse_rules(rules), parse_updates(updates))
}

fn parse_rules(rules: &str) -> Vec<Rule> {
    rules
        .lines()
        .map(|rule| rule.split_once("|").expect("Rule is expected to have two numbers"))
        .map(|(left, right)| (left.parse().unwrap(), right.parse().unwrap()))
        .collect()
}

fn parse_updates(updates: &str) -> Vec<Update> {
    updates
        .lines()
        .map(|update| update.split(',').map(|page| page.parse().unwrap()).collect())
        .collect()
}

// This works because each update does not contain duplicated pages
fn update_respect_rule(update: &[usize], rule: Rule) -> bool {
    let left = update.iter().enumerate().find_map(|(position, page)| (*page == rule.0).then_some(position));
    let right = update.iter().enumerate().find_map(|(position, page)| (*page == rule.1).then_some(position));

    match (left, right) {
        (Some(a), Some(b)) => a < b,
        _ => true,
    }
}

fn update_respect_rules(update: &[usize], rules: &[Rule]) -> bool {
    rules.iter().all(|rule| update_respect_rule(update, *rule))
}

fn middle_page(update: &[usize]) -> usize {
    *update.get((update.len() - 1) / 2).unwrap()
}

fn part_one(file: &str) -> usize {
    let (rules, updates) = parse_puzzle(file);

    updates.iter().filter(|update| update_respect_rules(update, &rules)).map(|update| middle_page(update)).sum()
}

fn sorted_update(update: &Update, rules: &[Rule]) -> Update {
    let mut sorted = update.clone();

    sorted.sort_by(|a, b| {
        let rule = rules.iter().find(|(left, right)| (left == a && right == b) || (left == b && right == a));

        match rule {
            Some((left, _)) if left == a => Ordering::Less,
            Some((left, _)) if left == b => Ordering::Greater,
            _ => Ordering::Equal,
        }
    });

    sorted
}

fn part_two(file: &str) -> usize {
    let (rules, updates) = parse_puzzle(file);

    updates.iter().filter(|update| !update_respect_rules(update, &rules)).map(|update| middle_page(&sorted_update(update, &rules))).sum()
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
        assert_eq!(part_one(input), 143);
    }

    #[test]
    fn test_part_two() {
        let input = include_str!("../resources/example");
        assert_eq!(part_two(input), 123);
    }
}
