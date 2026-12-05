use std::collections::HashSet;

use utils::read_input;

#[derive(Debug)]
enum Operation {
    Append(usize),
    Product(usize),
    Division(usize),
    Replace(String, String),
    Octal,
    Backspace,
}

impl Operation {
    fn from_string(s: &str) -> Operation {
        let s = s.trim();
        let button = &s[1..s.len() - 1];

        if button.contains("bksp") {
            return Operation::Backspace
        }
        else if button.contains("oct") {
            return Operation::Octal
        }
        else if button.contains("->") {
            let length = button.len();
            let first = button[0..1].to_string();
            let second = button[length - 1..length].to_string();

            return Operation::Replace(first, second)
        }
        else if button.contains("*") {
            let value = get_last_char_as_digit(button);

            return Operation::Product(value)
        }
        else if button.contains("/") {
            let value = get_last_char_as_digit(button);

            return Operation::Division(value)
        }

        let first = get_first_char_as_digit(button);
        Operation::Append(first)
    }

    fn perform_operation(&self, value: usize) -> usize {
        match self {
            Operation::Append(n) => value * 10 + n,
            Operation::Product(n) => value * n,
            Operation::Division(n) => value / n,
            Operation::Replace(x, y) => self.replace(x, y, value),
            Operation::Octal => self.octal(value),
            Operation::Backspace => self.backspace(value),
        }
    }

    fn replace(&self, x: &str, y: &str, value: usize) -> usize {
        let mut str_value = value.to_string();
        str_value = str_value.replace(x, y);
        str_value.parse::<usize>().unwrap()
    }

    fn octal(&self, value: usize) -> usize {
        let octal = format!("{value:o}");
        octal.parse::<usize>().unwrap()
    }

    fn backspace(&self, value: usize) -> usize {
        let str_value = value.to_string();
        str_value[0..str_value.len() - 1].parse::<usize>().unwrap_or(0)
    }
}

fn get_first_char_as_digit(button: &str) -> usize {
    char_to_digit(button.chars()
        .nth(0)
        .unwrap())
}

fn get_last_char_as_digit(button: &str) -> usize {
    char_to_digit(button.chars()
        .nth(button.len() - 1)
        .unwrap())
}


fn char_to_digit(c: char) -> usize {
    c.to_digit(10)
        .unwrap() as usize
}

fn main() {
    let input = read_input("inputs/day05pt1.txt");
    let buttons = get_buttons(&input);

    for button in &buttons {
        println!("{:?}", button);
    }

    part_1(&buttons);
    part_2(&buttons);
}

fn get_buttons(input: &str) -> Vec<Operation> {
    input.split_inclusive("]")
        .map(|str| Operation::from_string(str))
        .collect()
}

fn press_buttons_n_times(buttons: &[Operation], presses: usize, cutoff: Option<usize>) -> usize {
    let mut all_values: HashSet<usize> = HashSet::new();
    let mut values: HashSet<usize> = HashSet::from([0]);

    let max = cutoff.unwrap_or_else(|| usize::MAX);

    for _press in 0..presses {
        let mut new_values: HashSet<usize> = HashSet::new();

        for button in buttons {
            for value in &values {
                let new = button.perform_operation(*value);
                if new < max {
                    new_values.insert(new);
                }
            }
        }
        if new_values.is_subset(&all_values) {
            break;
        }
        all_values.extend(&new_values);
        values.clear();
        values.extend(&new_values);
        new_values.clear();
    }
    
    all_values.iter().sum::<usize>()
}

fn part_1(buttons: &[Operation]) {
    let sum = press_buttons_n_times(buttons, 3, None);

    println!("Part 1: {:?}", sum);
}

fn part_2(buttons: &[Operation]) {
    let sum = press_buttons_n_times(buttons, 1000000000, Some(10000));

    println!("Part 2: {:?}", sum);
}
