use std::env;
use std::fs;
use bitvec::prelude::*;
use std::collections::HashMap;

fn bit_to_usize(bit: &BitSlice) -> usize {
    let mut v = 0;

    for i in 0..bit.len() {
        if bit[i] {
            v |= 1 << (bit.len() - 1 - i);
        }
    }

    v
}

fn compute_packet_value(type_id: usize, values: Vec<usize>) -> usize {
    match type_id {
        0 => values.iter().sum(),
        1 => values.iter().product(),
        2 => *values.iter().min().unwrap(),
        3 => *values.iter().max().unwrap(),
        5 => (values[0] > values[1]) as usize,
        6 => (values[0] < values[1]) as usize,
        7 => (values[0] == values[1]) as usize,
        _ => panic!("Unhandled type_id: {}", type_id),
    }
}

fn parse_packet(bits: &BitSlice) -> (usize, usize) {
    let mut length = 6;
    let type_id: usize = bit_to_usize(&bits[3..6]);

    if type_id == 4 {
        let mut value: BitVec = BitVec::new();
        let mut binary_length = 0;

        for chunk in bits[6..].chunks(5) {
            binary_length += 5;
            for i in 1..5 {
                value.push(chunk[i]);
            }

            if chunk[0] == false {
                break;
            }
        }

        let decimal_value = bit_to_usize(&value);

        return (decimal_value, length + binary_length);
    }

    let length_type_id: bool = bits[6];
    let mut packet_values: Vec<usize> = Vec::new();

    length += 1;

    if length_type_id == false {
        length += 15;

        let start_length = length;
        let packet_size = bit_to_usize(&bits[7..7+15]);

        while length < start_length + packet_size {
            let (packet_value, packet_length) = parse_packet(&bits[length..]);

            packet_values.push(packet_value);

            length += packet_length;
        }
    } else {
        length += 11;

        let sub_packets = bit_to_usize(&bits[7..length]);

        for _ in 0..sub_packets {
            let (packet_value, packet_length) = parse_packet(&bits[length..]);

            packet_values.push(packet_value);

            length += packet_length;
        }
    }

    (compute_packet_value(type_id, packet_values), length)
}

fn ex(file: String) -> usize {
    let mut bits: BitVec = BitVec::new();
    let hex_map: HashMap<char, BitVec> = HashMap::from(
        [
            ('0', bitvec![0, 0, 0, 0]),
            ('1', bitvec![0, 0, 0, 1]),
            ('2', bitvec![0, 0, 1, 0]),
            ('3', bitvec![0, 0, 1, 1]),
            ('4', bitvec![0, 1, 0, 0]),
            ('5', bitvec![0, 1, 0, 1]),
            ('6', bitvec![0, 1, 1, 0]),
            ('7', bitvec![0, 1, 1, 1]),
            ('8', bitvec![1, 0, 0, 0]),
            ('9', bitvec![1, 0, 0, 1]),
            ('A', bitvec![1, 0, 1, 0]),
            ('B', bitvec![1, 0, 1, 1]),
            ('C', bitvec![1, 1, 0, 0]),
            ('D', bitvec![1, 1, 0, 1]),
            ('E', bitvec![1, 1, 1, 0]),
            ('F', bitvec![1, 1, 1, 1]),
        ]
    );

    for hex in file.chars() {
        for bit in hex_map.get(&hex).unwrap() {
            bits.push(*bit);
        }
    }

    let (r, _) = parse_packet(&bits);

    return r;
}

fn main() {
    let args: Vec<String> = env::args().collect();

    match args.len() {
        2 => println!("{}", ex(fs::read_to_string(&args[1]).expect("Something went wrong reading the file"))),
        _ => {
            assert_eq!(ex("C200B40A82".to_string()), 3);
            assert_eq!(ex("04005AC33890".to_string()), 54);
            assert_eq!(ex("880086C3E88112".to_string()), 7);
            assert_eq!(ex("CE00C43D881120".to_string()), 9);
            assert_eq!(ex("D8005AC2A8F0".to_string()), 1);
            assert_eq!(ex("F600BC2D8F".to_string()), 0);
            assert_eq!(ex("9C005AC2F8F0".to_string()), 0);
            assert_eq!(ex("9C0141080250320F1802104A08".to_string()), 1);
        },
    }
}
