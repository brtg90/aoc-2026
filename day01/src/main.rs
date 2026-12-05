use std::collections::HashMap;

use utils::read_lines;


fn main() {
    part_1();
    part_2();
}

fn get_number_occurrence(filename: &str) -> Vec<(usize, usize)> {
    let input = read_lines(filename);

    let mut map: HashMap<usize, usize> = HashMap::new();

    input.iter()
        .map(|x| x.parse::<usize>().unwrap())
        .for_each(|x| {
            map.entry(x).and_modify(|e| *e += 1).or_insert(1);
        });

    let mut sort: Vec<(usize, usize)> = map.iter()
        .map(|(&k, &v)| (v, k))
        .collect();

    sort.sort_by_key(|k| k.0);
    sort
}

fn part_1() {
    let sort = get_number_occurrence("./inputs/day01pt1.txt");

    let max_three: usize = sort.iter()
        .rev()
        .take(3)
        .map(|(_, v)| *v)
        .product();

    println!("Part 1: {max_three}");
}

fn part_2() {
    let sort = get_number_occurrence("./inputs/day01pt1.txt");

    let min_three: usize = sort.iter()
        .take(3)
        .map(|(_, v)| *v)
        .product();

    println!("Part 2: {:?}", min_three);
}
