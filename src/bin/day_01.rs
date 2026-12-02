use std::collections::HashMap;
use std::fs::File;
use std::io::{BufRead, BufReader};

fn main() {
    let file = File::open("inputs/day_01").unwrap();
    let reader = BufReader::new(file);

    let mut counts: HashMap<i32, i32> = HashMap::new();

    for line in reader.lines() {
        let line = line.unwrap();
        let id: i32 = line.parse().unwrap();
        *counts.entry(id).or_insert(0) += 1;
    }

    let mut tuples: Vec<_> = counts.into_iter().collect();
    // p1
    tuples.sort_by(|a, b| b.1.cmp(&a.1));
    let res: i32 = tuples.iter().take(3).map(|t| t.0).product();
    println!("{}", res);

    // p2
    tuples.sort_by(|a, b| a.1.cmp(&b.1));
    let res: i32 = tuples.iter().take(3).map(|t| t.0).product();
    println!("{}", res);
}
