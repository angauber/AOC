fn parse_reports(file: &str) -> Vec<Vec<usize>> {
    file
        .lines()
        .map(|line| line.split_whitespace())
        .map(|numbers| numbers.map(|number| number.parse().expect("number expected")).collect())
        .collect()
}

#[derive(PartialEq)]
enum Tendency {
    Increasing,
    Decreasing,
    Invalid
}

fn tendency(left: usize, right: usize) -> Tendency {
    let diff = (left as isize - right as isize).unsigned_abs();

    if diff == 0 || diff > 3 {
        return Tendency::Invalid;
    }

    if left < right {
        return Tendency::Increasing;
    }

    Tendency::Decreasing
}

fn is_valid_report(report: &[usize]) -> bool {
    report
        .windows(2)
        .map(|slice| tendency(slice[0], slice[1]))
        .reduce(|result, item| if item == result { result } else { Tendency::Invalid })
        .map_or(true, |tendency| tendency != Tendency::Invalid)
}

fn part_one(file: &str) -> usize {
    let reports = parse_reports(file);

    reports.iter().filter(|report| is_valid_report(report)).count()
}

fn part_two(file: &str) -> usize {
    let reports = parse_reports(file);

    let is_valid_report_with_dampening = |report: &[usize]| {
        if is_valid_report(report) {
            return true;
        }

        for i in 0..report.len() {
            let new_report: Vec<usize> = report
                .iter()
                .enumerate()
                .filter_map(|(index, value)| (index != i).then_some(*value))
                .collect();
        
            if is_valid_report(&new_report) {
                return true;
            }
        }

        false
    };

    reports.iter().filter(|report| is_valid_report_with_dampening(report)).count()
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
        assert_eq!(part_one(input), 2);
    }

    #[test]
    fn test_part_two() {
        let input = include_str!("../resources/example");
        assert_eq!(part_two(input), 4);
    }
}
