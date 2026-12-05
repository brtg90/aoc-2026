use std::collections::HashMap;

use utils::read_input;


fn main() {
    let input = read_input("./inputs/day02pt1.txt");

    let map: HashMap<char, usize> = HashMap::from([
        ('r', 0),
        ('o', 1),
        ('y', 2),
        ('g', 3),
        ('b', 4),
        ('v', 5),
    ]);

    part_1(&input, &map);
    part_2(&input, &map);
}

fn part_1(input: &str, map: &HashMap<char, usize>) {
    let mut distance = 0;
    let mut old = 0;
    let mut new = 0;

    input.chars()
        .for_each(|c| {
            new = *map.get(&c).unwrap();
            if old >= new {
                new += 6;
            }

            distance += new - old;
            old = new % 6;
        });

    println!("Part 1: {:?}", distance);
}

fn part_2(input: &str, map: &HashMap<char, usize>) {
    let mut characters: HashMap<char, usize> = HashMap::new();
    input.chars()
        .for_each(|c| {
            *characters.entry(c).or_insert(0) += 1;
        });

    // Starting point is r, so maximum distance is covered when going
    // r - v - b - g - y - o
    let order = ['v', 'b', 'g', 'y', 'o'];

    // let mut distance = 0;
    let mut old = 'r';

    let mut distance = *characters.get(&old).unwrap_or(&0) * 6;

    for new in order {
        if !characters.contains_key(&new) {
            continue
        }

        // All current elements count as steps of size six
        let current = characters[&new] - 1;
        distance += current * 6;

        let old_value = *map.get(&old).unwrap();
        let mut new_value = *map.get(&new).unwrap();

        if old_value >= new_value {
            new_value += 6;
        }

        distance += new_value - old_value;
        old = new;
    }

    println!("Part 2: {:?}", distance);
}
