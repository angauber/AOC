#![feature(let_chains)]

use std::cmp::Ordering;
use std::iter::zip;
use std::vec;
use Packet::*;

#[derive(Eq, Clone, Debug)]
enum Packet {
    Integer(usize),
    List(Vec<Packet>),
}

impl PartialOrd for Packet {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Packet {
    fn cmp(&self, other: &Self) -> Ordering {
        match (self, other) {
            (Integer(l_value), Integer(r_value)) => l_value.cmp(r_value),
            (List(l_list), List(r_list)) => zip(l_list, r_list)
                .find_map(|(l_value, r_value)| match l_value.cmp(r_value) {
                    Ordering::Equal => None,
                    ord => Some(ord),
                })
                .unwrap_or_else(|| l_list.len().cmp(&r_list.len())),
            (Integer(l_value), List(_)) => List(vec![Integer(*l_value)]).cmp(other),
            (List(_), Integer(r_value)) => self.cmp(&List(vec![Integer(*r_value)])),
        }
    }
}

impl PartialEq for Packet {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other).is_eq()
    }
}

fn parse_packet(packet: &str) -> Packet {
    let mut chars = packet.chars();
    let mut values: Vec<Packet> = vec![];

    let mut list = String::new();
    let mut current = chars.next();

    while let Some(c) = current && !"[]".contains(c) {
        list.push(c);
        current = chars.next();
    }

    let trimmed_list = list.trim_matches(',');

    if !trimmed_list.is_empty() {
        list.trim_matches(',')
            .split(',')
            .map(|nb| nb.parse().unwrap())
            .for_each(|nb| values.push(Integer(nb)));
    }

    if current == Some('[') {
        let mut open_brackets = 1;
        let mut list = String::new();

        current = chars.next();

        while let Some(c) = current && open_brackets > 0 {
            open_brackets += match c {
                '[' => 1,
                ']' => -1,
                _  => 0,
            };
            if open_brackets > 0 {
                list.push(c);
                current = chars.next();
            }
        }

        values.push(match list.is_empty() {
            true => List(vec![]),
            false => parse_packet(&list),
        });

        if current.is_some() {
            match parse_packet(chars.as_str()) {
                Integer(nb) => values.push(Integer(nb)),
                List(mut sub_values) => values.append(&mut sub_values),
            };
        }
    }

    List(values)
}

fn part_one(file: &str) -> usize {
    file.trim()
        .split("\n\n")
        .map(|pair| pair.split_once('\n').unwrap())
        .map(|(left, right)| (parse_packet(left), parse_packet(right)))
        .into_iter()
        .enumerate()
        .filter_map(|(index, pair)| (pair.0 <= pair.1).then_some(index + 1))
        .sum()
}

fn part_two(file: &str) -> usize {
    let mut packets: Vec<Packet> = file
        .trim()
        .replace("\n\n", "\n")
        .lines()
        .map(parse_packet)
        .collect();

    let divider_packets = vec![parse_packet("[[2]]"), parse_packet("[[6]]")];

    for divider_packet in divider_packets.clone() {
        packets.push(divider_packet);
    }

    packets.sort();

    packets
        .iter()
        .enumerate()
        .filter_map(|(index, packet)| divider_packets.contains(packet).then_some(index + 1))
        .product()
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
        assert_eq!(part_one(input), 13);
    }

    #[test]
    fn test_part_two() {
        let input = include_str!("../resources/example");
        assert_eq!(part_two(input), 140);
    }
}
