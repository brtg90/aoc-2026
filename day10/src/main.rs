use std::collections::{HashMap, HashSet, VecDeque};
use std::fmt;

use utils::read_input;

const VALID_MOVES: [(isize, isize); 4] = [(1, 0), (-1, 0), (0, 1), (0, -1)];

#[derive(Debug)]
struct Grid {
    grid: HashMap<isize, char>,
    rows: isize,
    columns: isize,
    robots: Vec<isize>,
    shelters: Vec<isize>,
}

impl Grid {
    fn from_string(input: &[&str]) -> Grid {
        let rows = input.len() as isize;
        let columns = input[0].len() as isize;

        let mut robots = vec![];
        let mut shelters = vec![];
        let mut grid: HashMap<isize, char> = HashMap::new();

        input.iter()
            .enumerate()
            .for_each(|(row_no, line)| {
                line.chars()
                    .enumerate()
                    .for_each(|(col_no, character)| {
                        let entry = row_no as isize * columns + col_no as isize;
                        grid.insert(entry, character);

                        if character == 'S' {
                            shelters.push(entry);
                        }
                        if character == '@' {
                            robots.push(entry);
                        }
                    });
            });

        Grid { grid, rows, columns, robots, shelters }
    }

    fn get_position(&self, row: isize, column: isize) -> Option<&char> {
        if row >= self.rows || column >= self.columns {
            return None;
        }

        self.grid.get(&(row * self.columns + column))
    }

    fn convert_to_coordinate(&self, index: isize) -> (isize, isize) {
        (index / self.columns, index % self.columns)
    }

    fn convert_from_coordinate(&self, position: (isize, isize)) -> isize {
        position.0 * self.columns + position.1
    }

    fn valid_step(&self, old: &isize, new: &isize) -> bool {
        let old_coordinates = self.convert_to_coordinate(*old);
        let new_coordinates = self.convert_to_coordinate(*new);

        if !self.valid_point(&new_coordinates) {
            return false;
        }

        if  (new_coordinates.0 - old_coordinates.0).abs() +
            (new_coordinates.1 - old_coordinates.1).abs() != 1 {
            return false;
        }

        match self.grid.get(&new).unwrap() {
            '.' => true,
            'S' => true,
            _   => false,
        }
    }

    fn valid_point(&self, point: &(isize, isize)) -> bool {
        point.0 >= 0 && point.0 < self.rows && point.1 >= 0 && point.1 < self.columns
    }

    fn valid_index(&self, index: isize) -> bool {
        self.valid_point(&self.convert_to_coordinate(index))
    }
}

impl fmt::Display for Grid {
    // This trait requires `fmt` with this exact signature.
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let mut result = String::from("\n");
        for row in 0..self.rows {
            for col in 0..self.columns {
                let element = row * self.columns + col;
                let character = &self.grid.get(&element).unwrap();
                result.push_str(&format!("{}", character));
            }
            result.push_str("\n");
        }

        write!(f, "{result}")
    }
}

fn bfs(grid: &Grid, start: isize, goal: isize) -> usize {
    let mut queue = VecDeque::from(vec![(start, 0)]);
    let mut visited = HashSet::new();

    while !queue.is_empty() {
        let (position, steps) = queue.pop_front().unwrap();

        visited.insert(position);

        if position == goal {
            return steps;
        }

        let moves = VALID_MOVES.iter()
            .map(|movement| {
                let current = grid.convert_to_coordinate(position);
                let new = (current.0 + movement.0, current.1 + movement.1);
                (grid.convert_from_coordinate(new),steps + 1)
            })
            .filter(|(new, _)| grid.valid_index(*new))
            .filter(|(new, _)| grid.valid_step(&position, new))
            .filter(|(new, _)| !visited.contains(new))
            .collect::<Vec<(isize, usize)>>();

        queue.extend(moves);
    }

    0
}

fn main() {
    let input = read_input("inputs/day10pt1.txt");
    let maps = load_maps(&input);

    for map in &maps {
        println!("{}", map);
        let robot_pos: Vec<(isize, isize)> = map.robots.iter()
            .map(|robot| map.convert_to_coordinate(*robot))
            .collect();
        let shelters_pos: Vec<(isize, isize)> = map.shelters.iter()
            .map(|shelter| map.convert_to_coordinate(*shelter))
            .collect();
        println!("Location of robots: {:?}", robot_pos);
        println!("Location of shelters: {:?}", shelters_pos);
    }
    part_1(&maps);
    part_2();
}

fn load_maps(input: &String) -> Vec<Grid> {
    input.split("\r\n\r\n")
        .map(|lines| {
            let vec_lines: Vec<&str> = lines.split("\r\n").collect();
            Grid::from_string(&vec_lines)
        })
        .collect()
}

fn part_1(maps: &[Grid]) {
    let mut product: usize = 1;

    for map in maps {
        let robots = &map.robots;
        let shelters = &map.shelters;

        let mut robot_dist: HashMap<(usize, usize), usize> = HashMap::new();

        for (robot_num, robot_pos) in robots.iter().enumerate() {
            for (shelter_num, shelter_pos) in shelters.iter().enumerate() {
                robot_dist.insert((robot_num, shelter_num), bfs(map, *robot_pos, *shelter_pos));
            }
        }

        // All robots can only go to one shelter, it seems
        product *= robot_dist.values().sum::<usize>();

    }
    println!("\nPart 1: {:?}", product);
}

fn part_2() {
    println!("Part 2: {:?}", 0);
}
