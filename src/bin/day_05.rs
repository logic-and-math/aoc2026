use std::collections::HashSet;
use std::fs::{File, read};
use std::io::{BufRead, BufReader};

fn get_new_number(current_number: u32, b: &Vec<char>) -> u32 {
    let mut new_number: u32 = 0;
    if b.len() == 1 {
        let mut current_number_chars: Vec<char> = current_number.to_string().chars().collect();
        current_number_chars.push(b[0]);
        new_number = current_number_chars
            .iter()
            .collect::<String>()
            .parse()
            .unwrap();
    } else if b[0] == '*' {
        new_number = b[1].to_digit(10).unwrap() * current_number;
    } else if b[0] == '/' {
        new_number = current_number / b[1].to_digit(10).unwrap();
    } else if b[2] == '>' {
        let from = b[0];
        let to = b[3];
        new_number = current_number
            .to_string()
            .chars()
            .map(|c| if c == from { to } else { c })
            .collect::<String>()
            .parse()
            .unwrap();
    } else if b[0] == 'o' {
        new_number = format!("{:o}", current_number).parse().unwrap();
    } else if b[0] == 'b' {
        let mut current_number_chars: Vec<char> = current_number.to_string().chars().collect();
        if current_number_chars.len() == 1 {
            new_number = 0;
        } else {
            current_number_chars.pop();
            new_number = current_number_chars
                .iter()
                .collect::<String>()
                .parse()
                .unwrap();
        }
    }

    new_number
}

fn p1(
    current_index: usize,
    current_number: u32,
    max_presses: usize,
    buttons: &Vec<Vec<char>>,
    results: &mut HashSet<u32>,
) {
    if current_index == max_presses {
        results.insert(current_number);
        return;
    }

    for b in buttons {
        let new_number = get_new_number(current_number, &b);
        p1(current_index + 1, new_number, max_presses, buttons, results);
    }
}

fn p2(
    current_index: usize,
    current_number: u32,
    buttons: &Vec<Vec<char>>,
    results: &mut HashSet<u32>,
) {
    for b in buttons {
        let new_number = get_new_number(current_number, &b);
        if new_number.to_string().len() > 4 {
            continue;
        }

        if results.contains(&new_number) {
            continue;
        }

        results.insert(new_number);

        p2(current_index + 1, new_number, buttons, results);
    }
}

fn main() {
    let file = File::open("inputs/day_05").unwrap();
    let mut line = String::new();
    let _ = BufReader::new(file).read_line(&mut line);

    let buttons: Vec<Vec<char>> = line
        .split(" ")
        .map(|b| b.replace("[", "").replace("]", "").chars().collect())
        .collect();

    println!("{:?}", buttons);

    let mut results: HashSet<u32> = HashSet::new();
    p1(0, 0, 3, &buttons, &mut results);
    println!("{:?}", results.iter().sum::<u32>());

    let mut results: HashSet<u32> = HashSet::new();
    p2(0, 0, &buttons, &mut results);
    println!("{:?}", results.iter().sum::<u32>());
}
