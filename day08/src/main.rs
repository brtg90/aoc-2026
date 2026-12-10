use std::collections::HashMap;
use std::ops::Range;

use utils::read_lines;

fn main() {
    let input = read_lines("inputs/day08pt1.txt");
    let (seed, start, length) = parse_instructions(&input);
    part_1(&seed, start, length);
    part_2(&seed, start + 100000000000000, length);
}

fn parse_instructions(input: &[String]) -> (String, usize, usize) {
    let mut iter = input.iter();
    let seed = iter.next()
        .map(|line| line.split(" ").collect::<Vec<&str>>()[1])
        .unwrap()
        .to_string();
    let start = iter.next()
        .map(|line| line.split(": ").collect::<Vec<&str>>()[1])
        .map(|str| str.parse::<usize>().unwrap())
        .unwrap();

    let length = iter.next()
        .map(|line| line.split(": ").collect::<Vec<&str>>()[1])
        .map(|str| str.parse::<usize>().unwrap())
        .unwrap();

    (seed, start, length)
}

fn solve_password(seed: &str, start: usize, length: usize) -> String {
    // Store (new position: old position) key-value pairs
    let mut mapping: HashMap<usize, usize> = HashMap::new();
    (0..seed.len())
        .for_each(|pos| {mapping.insert(pos, pos);});

    let original_length = seed.len();
    let mut curr_length = seed.len();
    let mut index = 0;

    while curr_length < start + length {
        let slice_length = index + 1;

        let new_range: Range<usize> = index..index + slice_length;
        curr_length += new_range.len() - 1;


        new_range.rev()
            .enumerate()
            .for_each(|(i, old_pos)| {
                let new_pos = i + curr_length;
                let mut pos = old_pos;
                while pos >= original_length {
                    pos = *mapping.get(&pos).unwrap_or(&pos);
                }
                mapping.insert(new_pos, pos);
            });


        // We don't need to keep the old values that will not be used again
        if index > original_length {
            mapping.remove(&index);
        }

        if index % 1_000_000 == 0 {
            println!("million down");
        }
        index += 1;
    }

    // println!("Mapping: {:?}", mapping);

    let output: String = ((start - 1)..(start + length - 1))
        .map(|pos| {

            let original = mapping.get(&pos).unwrap();
            seed.chars().nth(*original).unwrap_or(' ')
        })
        .collect();

    output

}

fn part_1(seed: &str, start: usize, length: usize) {
    let output = solve_password(seed, start, length);

    println!("Part 1: {:?}", output);
}

fn part_2(seed: &str, start: usize, length: usize) {
    let output = solve_password(seed, start, length);
    println!("Part 2: {:?}", output);
}
