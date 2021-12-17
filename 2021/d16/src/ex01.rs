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

fn parse_packet(bits: &BitSlice, mut len: usize) -> (usize, usize)
{
    let version: usize = bit_to_usize(&bits[0..3]);
    let type_id: usize = bit_to_usize(&bits[3..6]);

    len += 6;

    println!("{}", bits);
    println!("version: {}\ntype_id: {}", version, type_id);

    if type_id == 4 {
        let mut value: BitVec = BitVec::new();
        let mut literal_len = 0;

        for chunk in bits[6..].chunks(5) {
            literal_len += 5;
            for i in 1..5 {
                value.push(chunk[i]);
            }

            if chunk[0] == false {
                break;
            }
        }

        let literal_value = bit_to_usize(&value);

        println!("{}\ndecimal value: {}\nof len: {}", value, literal_value, literal_len);

        len += literal_len;

        return (version, len);
    } else {
        println!("operator packet");

        let length_type_id: bool = bits[6];

        len += 1;

        if length_type_id == false {
            len += 15;

            let packet_size = bit_to_usize(&bits[7..7+15]);
            let mut start_at = 3 + 3 + 1 + 15;
            let start_len = len;
            let mut total_sub_version = 0;

            println!("packet size: {}", packet_size);

            // sub packets
            while len < start_len + packet_size {
                let (sub_version, new_len) = parse_packet(&bits[start_at..], len);

                start_at += new_len - len;
                total_sub_version += sub_version;
                len = new_len;
            }

            return (version + total_sub_version, len);
        } else {
            len += 11;

            let sub_packets = bit_to_usize(&bits[7..7+11]);
            let mut total_sub_version = 0;
            let mut start_at = 3 + 3 + 1 + 11;

            println!("sub packets: {}", sub_packets);

            for _ in 0..sub_packets {
                println!("len fi: {} - start_at: {}", len, start_at);
                let (packet_version, new_len) = parse_packet(&bits[start_at..], len);

                start_at += new_len - len;
                total_sub_version += packet_version;
                len = new_len;
            }

            return (version + total_sub_version, len);
        }
    }
}

fn ex(file: String) -> usize {
    let mut bits: BitVec = BitVec::new();
    let hex_map: HashMap<char, BitVec> = HashMap::from([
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
    ]);

    for hex in file.chars() {
        for bit in hex_map.get(&hex).unwrap() {
            bits.push(*bit);
        }
    }

    println!("------------------------");

    let (r, _) = parse_packet(&bits, 0);

    println!("r: {}", r);

    r
}

fn main() {
    let args: Vec<String> = env::args().collect();

    match args.len() {
        2 => println!("{}", ex(fs::read_to_string(&args[1]).expect("Something went wrong reading the file"))),
        _ => {
            assert_eq!(ex("8A004A801A8002F478".to_string()), 16);
            assert_eq!(ex("620080001611562C8802118E34".to_string()), 12);
            assert_eq!(ex("C0015000016115A2E0802F182340".to_string()), 23);
            assert_eq!(ex("A0016C880162017C3686B18A3D4780".to_string()), 31);
        },
    }
}
