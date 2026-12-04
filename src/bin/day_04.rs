use std::collections::HashSet;
use std::fs::{File, read};
use std::io::{BufRead, BufReader};

fn check_solution(instruction: &mut Vec<char>, line: &Vec<char>, instruction_size: usize) -> bool {
    let mut generated_line = instruction.clone();
    // x will be filled in the future by our solver; its use is to allow dynamic branching earlier in the recursion
    for _ in 0..(instruction_size - instruction.len()) {
        generated_line.push('x');
    }

    loop {
        if generated_line.len() >= line.len() {
            break;
        }
        generated_line.append(&mut generated_line.clone());
    }

    let mut ok = true;
    for (i, c) in line.iter().enumerate() {
        if *c != '?' && generated_line[i] != 'x' && *c != generated_line[i] {
            ok = false;
        }
    }

    ok
}

fn has_solution(
    instruction: &mut Vec<char>,
    current_index: usize,
    instruction_size: usize,
    letters: &HashSet<char>,
    line: &Vec<char>,
) -> bool {
    if current_index == instruction_size {
        return check_solution(instruction, line, instruction_size);
    }

    let possible = check_solution(instruction, line, instruction_size);
    if !possible {
        return false;
    }

    for c in letters {
        instruction.push(*c);
        let ok = has_solution(
            instruction,
            current_index + 1,
            instruction_size,
            letters,
            line,
        );
        if ok {
            return ok;
        }
        instruction.pop();
    }

    false
}

fn main() {
    let lines: Vec<String> = BufReader::new(File::open("inputs/day_04").unwrap())
        .lines()
        .map(|l| l.unwrap())
        .collect();

    // p1
    let mut total = 0;
    for line in &lines {
        let line: Vec<char> = line.chars().collect();
        let mut letters: HashSet<char> = line.iter().copied().filter(|&c| c != '?').collect();
        if letters.is_empty() {
            letters.insert('?');
        }

        for size in 1..line.len() + 1 {
            let mut instruction: Vec<char> = Vec::new();

            let ok = has_solution(&mut instruction, 0, size, &letters, &line);
            if ok {
                total += size;
                break;
            }
        }
    }
    println!("{}", total);

    // p2
    let lines: Vec<String> = lines.into_iter().collect();
    let line: Vec<char> = lines.join("").chars().collect();

    let mut letters: HashSet<char> = line.iter().copied().filter(|&c| c != '?').collect();
    if letters.is_empty() {
        letters.insert('?');
    }

    let mut total = 0;
    for size in 1..line.len() + 1 {
        let mut instruction: Vec<char> = Vec::new();

        let ok = has_solution(&mut instruction, 0, size, &letters, &line);
        if ok {
            total += size;
            break;
        }
    }

    println!("{}", total);
}
