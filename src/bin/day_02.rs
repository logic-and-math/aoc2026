use std::collections::HashMap;
use std::fs::File;
use std::io::{BufRead, BufReader};

fn distance(waypoints: &String, chars: &HashMap<char, i32>) -> i32 {
    let mut current_char = 'r';
    let mut distance: i32 = 0;

    for w in waypoints.chars() {
        let current_index = chars[&current_char];
        let next_index = chars[&w];

        if next_index <= current_index {
            distance += 5 - current_index; // end of series
            distance += next_index + 1;
        } else {
            distance += next_index - current_index;
        }

        current_char = w;
    }

    distance
}
fn main() {
    let file = File::open("inputs/day_02").unwrap();
    let mut waypoints = String::new();
    let _ = BufReader::new(file).read_line(&mut waypoints);

    let chars: HashMap<char, i32> =
        HashMap::from([('r', 0), ('o', 1), ('y', 2), ('g', 3), ('b', 4), ('v', 5)]);

    let p1 = distance(&waypoints, &chars);
    println!("{}", p1);

    let sort_order: HashMap<char, i32> = chars
        .iter()
        .map(|e| (*e.0, if *e.0 == 'r' { 0 } else { 6 - *e.1 }))
        .collect();

    let mut sorted: Vec<char> = waypoints.chars().collect();
    sorted.sort_by_key(|k| sort_order[k]);
    let sorted: String = sorted.into_iter().collect();

    let p2 = distance(&sorted, &chars);
    println!("{}", p2);
}
