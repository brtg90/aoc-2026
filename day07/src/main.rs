use std::collections::{HashMap, HashSet};

use utils::read_lines;

#[derive(Clone, Debug, Eq, PartialEq, Hash)]
enum Instruction {
    At(isize, isize),
    From(isize, isize, String),
    Between(String, String),
}

impl Instruction {
    fn from_str(line: &str) -> Instruction {
        let split = line.split(" ").collect::<Vec<&str>>();

        if split.contains(&"at") {
            let numbers_str = split[3].split(",")
                .map(|str| str.parse::<isize>().unwrap())
                .collect::<Vec<isize>>();
            Instruction::At(numbers_str[0], numbers_str[1])
        }
        else if split.contains(&"from") {
            let numbers_str = split[2].split(",")
                .map(|str| str.parse::<isize>().unwrap())
                .collect::<Vec<isize>>();
            Instruction::From(numbers_str[0], numbers_str[1], split[4].to_string())
        }
        else {
            Instruction::Between(String::from(split[3]), String::from(split[5]))
        }
    }

    fn is_solvable(&self, known: &HashMap<String, (isize, isize)>) -> bool {
        match self {
            Instruction::From(_, _, reference) => known.contains_key(reference),
            Instruction::Between(reference1, reference2) =>
                known.contains_key(reference1) && known.contains_key(reference2),
            _ => true,
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq, Hash)]
struct Equation {
    name: String,
    instruction: Instruction,
}

impl Equation {
    fn from_str(line: &str) -> Equation {
        let name = line.split(" ").nth(0).unwrap().to_string();
        let instruction = Instruction::from_str(line);
        Equation { name, instruction }
    }

    fn is_solvable(&self, known: &HashMap<String, (isize, isize)>) -> bool {
        self.instruction.is_solvable(known)
    }

    fn solve(&self, known: &HashMap<String, (isize, isize)>) -> (isize, isize) {
        // Assume is_solvable() is called before calling solve()
        match &self.instruction {
            Instruction::At(x, y) => (*x, *y),
            Instruction::From(dx, dy, reference) => {
                let position = known.get(reference).unwrap();
                (position.0 + dx, position.1 + dy)
            },
            Instruction::Between(reference1, reference2) => {
                let position_1 = known.get(reference1).unwrap();
                let position_2 = known.get(reference2).unwrap();
                let dx = (position_1.0 - position_2.0) / 2;
                let dy = (position_1.1 - position_2.1) / 2;
                (position_1.0 - dx, position_1.1 - dy)
            }
        }
    }

    fn get_requirements(&self) -> Vec<String> {
        match &self.instruction {
            Instruction::At(x, y) => vec![],
            Instruction::Between(reference1, reference2) =>
                vec![reference1.to_string(), reference2.to_string()],
            Instruction::From(_, _, reference) => vec![reference.to_string()],
        }
    }
}

fn main() {
    let input = read_lines("inputs/day07pt1.txt");

    let known = part_1(&input);
    part_2(&known);
}

fn part_1(input: &[String]) -> HashMap<String, (isize, isize)> {
    let mut known = HashMap::new();
    let mut equations: HashSet<Equation> = HashSet::new();

    let goal_1 = String::from("SHOVEL");
    let goal_2 = String::from("X");

    let mut reached_1 = false;
    let mut reached_2 = false;

    // Start by getting the requirements for the two goals
    equations = input.iter()
        .filter(|line| line.starts_with(&goal_1) || line.starts_with(&goal_2))
        .map(|line| Equation::from_str(line))
        .collect();

    let mut to_visit: HashSet<String> = HashSet::from([goal_1.clone(), goal_2.clone()]);

    while !to_visit.is_empty() {
        let mut new: HashSet<String> = HashSet::new();

        for new_line in to_visit.iter() {
            println!("new line: {new_line:?}");
            let equation = input.iter()
                .filter(|line| line.starts_with(new_line))
                .map(|line| Equation::from_str(line))
                .nth(0);

            if equation == None {
                continue
            }

            let equation = equation.unwrap();

            if !equation.is_solvable(&known) {
                new.extend(equation.get_requirements().clone());
                equations.insert(equation.clone());
            }
            else {
                let pos = equation.solve(&known);
                known.insert(equation.name ,pos);
            }

        }
        if new.is_empty() {
            break
        }
        to_visit = new;
    }

    println!("known: {:?}", known);

    // input.iter()
    //     .for_each(|line| {
    //         let equation = Equation::from_str(line);
    //         if equation.is_solvable(&known) {
    //             // Pass the empty map, only defined points at this point (no calculation involved)
    //             let pos = equation.solve(&known);
    //             known.insert(equation.name, pos);
    //         }
    //         else {
    //             equations.insert(equation);
    //         }
    //     });
    //
    'outer: while !equations.is_empty() {
        let mut remove: HashSet<Equation> = HashSet::new();

        for equation in &mut equations.iter() {
            if equation.is_solvable(&known) {
                let pos = equation.solve(&known);
                known.insert(equation.name.clone(), pos);
                remove.insert(equation.clone());
                if equation.name == goal_1 {
                    reached_1 = true;
                }
                if equation.name == goal_2 {
                    reached_2 = true;
                }
                if reached_1 && reached_2 {
                    break 'outer;
                }
            }
        }

        equations = equations.difference(&remove).map(|point| point.clone()).collect();
    }

    let position = known.get(&goal_1).unwrap();
    println!("Part 1: {:?}", position);
    known
}

fn part_2(known: &HashMap<String, (isize, isize)>) {
    let position = known.get(&String::from("X")).unwrap();
    println!("Part 2: {:?}", position);
}
