use std::collections::HashSet;

fn is_marker<'a>(chars: &[(usize, char)], marker_len: usize) -> bool {
    chars.iter().map(|(_, c)| c).collect::<HashSet<_>>().len() == marker_len
}

fn first_marker_position(file: &str, marker_len: usize) -> usize {
    file.char_indices()
        .collect::<Vec<_>>()
        .windows(marker_len)
        .find_map(|chars| match is_marker(chars, marker_len) {
            true => Some(chars[marker_len - 1].0 + 1),
            false => None,
        })
        .unwrap()
}

fn part_one(file: &str) -> usize {
    first_marker_position(file, 4)
}

fn part_two(file: &str) -> usize {
    first_marker_position(file, 14)
}

fn main() {
    let input = include_str!("../resources/input");

    println!("Part one answer: {:?}", part_one(&input));
    println!("Part two answer: {:?}", part_two(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    const TESTS: [(&str, (usize, usize)); 4] = [
        ("bvwbjplbgvbhsrlpgdmjqwftvncz", (5, 23)),
        ("nppdvjthqldpwncqszvftbrmjlhg", (6, 23)),
        ("nznrnfrfntjfmvfwmzdfjlvtqnbhcprsg", (10, 29)),
        ("zcfzfwzzqfrljwzlrfnpqdbhtmscgvjw", (11, 26)),
    ];

    #[test]
    fn test_part_one() {
        let input = include_str!("../resources/example");
        assert_eq!(part_one(&input), 7);

        for (input, (result, _)) in TESTS {
            assert_eq!(part_one(input), result);
        }
    }

    #[test]
    fn test_part_two() {
        let input = include_str!("../resources/example");
        assert_eq!(part_two(&input), 19);

        for (input, (_, result)) in TESTS {
            assert_eq!(part_two(input), result);
        }
    }
}
