use std::cmp::min;
use std::collections::{HashMap, HashSet};

use utils::read_lines;


fn main() {
    let input = read_lines("inputs/day04pt1.txt");
    part_1(&input);
    part_2(&input);
}

fn find_minimum_instructions(barcode: &str) -> usize {
    let length = barcode.len();

    let mut char_map: HashMap<usize, char> = HashMap::new();
    barcode.chars()
        .enumerate()
        .for_each(|(i, c)| {
            char_map.insert(i, c);
        });

    let mut char_set: HashSet<char> = HashSet::from_iter(char_map.values().cloned());
    char_set.remove(&'?');

    let min_length = char_set.len();
    if min_length < 2 {
        // Only 1 letter or only question marks
        return 1;
    }

    let mut instructions = min_length;

    'outer: loop {
        let mut substring = barcode[0..instructions].to_string();

        for (i, ch) in barcode.chars().enumerate().skip(instructions) {
            let sub_index = i % instructions;
            let sub_char = substring.chars().nth(sub_index).unwrap();
            if ch != sub_char {
                if ch == '?' {
                    continue
                }
                if sub_char == '?' {
                    if i == length - 1 {
                        break 'outer;
                    }
                    substring.replace_range(sub_index..sub_index + 1, &String::from(ch));
                }
                else {
                    instructions += 1;
                    continue 'outer;
                }
            }
        }
        // Ending up here means the whole string passed the check
        break;

    }
    instructions
}

fn part_1(input: &[String]) {
    let mut instructions = 0;

    input.iter()
        .for_each(|barcode| instructions += find_minimum_instructions(barcode));

    println!("Part 1: {:?}", instructions);
}

fn part_2(input: &[String]) {

    let mut oneline = String::new();
    for string in input {
        oneline += string;
    }

    let instructions = find_minimum_instructions(&oneline);

    println!("Part 2: {:?}", instructions);
}
