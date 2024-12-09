type FileId = usize;
type Block = Option<FileId>;
type Blocks = Vec<Block>;
type WholeBlock = (Block, usize);
type WholeBlocks = Vec<WholeBlock>;
type File = (FileId, usize);

fn parse_blocks(puzzle: &str) -> Blocks {
    let numbers = puzzle
        .chars()
        .filter_map(|d| d.to_digit(10))
        .collect::<Vec<u32>>();

    numbers
        .chunks(2)
        .map(|slice| match slice.len() {
            1 => (slice[0] as usize, 0),
            2 => (slice[0] as usize, slice[1] as usize),
            _ => panic!("invalid chunk"),
        })
        .enumerate()
        .flat_map(|(id, (blocks, free_space))| {
            vec![Some(id); blocks]
                .into_iter()
                .chain(vec![None; free_space])
        })
        .collect()
}

fn parse_whole_blocks(puzzle: &str) -> WholeBlocks {
    let numbers = puzzle
        .chars()
        .filter_map(|d| d.to_digit(10))
        .collect::<Vec<u32>>();

    numbers
        .chunks(2)
        .map(|slice| match slice.len() {
            1 => (slice[0] as usize, 0),
            2 => (slice[0] as usize, slice[1] as usize),
            _ => panic!("invalid chunk"),
        })
        .enumerate()
        .flat_map(|(id, (blocks, free_space))| match free_space {
            0 => vec![(Some(id), blocks)],
            n => vec![(Some(id), blocks), (None, n)],
        })
        .collect()
}

fn compact_blocks(blocks: &mut Blocks) {
    if blocks.iter().all(|block| block.is_some()) {
        return;
    }

    let last_block = blocks.pop().expect("filesystem is empty");

    if last_block.is_none() {
        return compact_blocks(blocks);
    }

    for block in &mut *blocks {
        if block.is_none() {
            *block = last_block;
            break;
        }
    }

    compact_blocks(blocks);
}

fn free_space_at(whole_blocks: &WholeBlocks, index: usize) -> usize {
    let (block, length) = match whole_blocks.get(index) {
        None => (None, 0),
        Some(b) => *b,
    };

    match block {
        None => length,
        _ => 0,
    }
}

fn compact_whole_blocks(whole_blocks: &mut WholeBlocks, to_compact: Block) {
    let (file_index, (file_id, file_length)): (usize, File) = match to_compact {
        Some(id_to_compact) => whole_blocks
            .iter()
            .enumerate()
            .find_map(|(index, (block, len))| match block {
                Some(id) if id_to_compact == *id => Some((index, (*id, *len))),
                _ => None,
            })
            .unwrap(),
        None => whole_blocks
            .iter()
            .enumerate()
            .rev()
            .find_map(|(index, (block, len))| block.and_then(|id| Some((index, (id, *len)))))
            .unwrap(),
    };

    if file_id == 0 {
        return;
    }

    let mut moved = false;
    let mut new_free_space: Option<(usize, usize)> = None;

    for (index, (block_id, block_len)) in &mut whole_blocks.iter_mut().enumerate() {
        if block_id.is_some() || *block_len < file_length || index > file_index {
            continue;
        }

        let free_space_left = *block_len - file_length;
        if free_space_left > 0 {
            new_free_space = Some((index + 1, free_space_left));
        }

        *block_id = Some(file_id);
        *block_len = file_length;

        moved = true;

        break;
    }

    if moved {
        let left = free_space_at(whole_blocks, file_index - 1);
        let right = free_space_at(whole_blocks, file_index + 1);

        whole_blocks[file_index] = (None, file_length + left + right);

        if right > 0 {
            whole_blocks.remove(file_index + 1);
        }

        if left > 0 {
            whole_blocks.remove(file_index - 1);
        }
    }

    if let Some((new_index, free_space)) = new_free_space {
        whole_blocks.insert(new_index, (None, free_space));
    }

    compact_whole_blocks(whole_blocks, Some(file_id - 1));
}

fn part_one(file: &str) -> usize {
    let mut filesystem = parse_blocks(file);

    compact_blocks(&mut filesystem);

    filesystem
        .into_iter()
        .enumerate()
        .map(|(index, id)| index * id.unwrap())
        .sum()
}

fn part_two(file: &str) -> usize {
    let mut whole_blocks = parse_whole_blocks(file);

    compact_whole_blocks(&mut whole_blocks, None);

    whole_blocks
        .into_iter()
        .flat_map(|(block, len)| match block {
            Some(id) => vec![id; len],
            None => vec![0; len],
        })
        .enumerate()
        .map(|(index, id)| index * id)
        .sum()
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
        assert_eq!(part_one(input), 1928);
    }

    #[test]
    fn test_part_two() {
        let input = include_str!("../resources/example");
        assert_eq!(part_two(input), 2858);
    }
}
