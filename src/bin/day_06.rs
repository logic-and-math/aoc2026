use std::collections::{HashMap, HashSet};
use std::fs::File;
use std::io::{BufRead, BufReader};

fn main() {
    let lines: Vec<String> = BufReader::new(File::open("inputs/day_06").unwrap())
        .lines()
        .map(|l| l.unwrap())
        .collect();

    let mut light_to_connections: HashMap<u32, HashSet<u32>> = HashMap::new();

    for line in lines {
        let parts: Vec<&str> = line.split("-").collect();
        let source: u32 = parts[0].parse().unwrap();

        let destinations: Vec<u32> = parts[1].split(",").map(|d| d.parse().unwrap()).collect();
        let source_connections = light_to_connections.entry(source).or_insert(HashSet::new());
        source_connections.extend(destinations.clone());

        for d in destinations {
            let d_connections = light_to_connections.entry(d).or_insert(HashSet::new());
            d_connections.insert(source);
        }
    }

    let matrix_size = light_to_connections.keys().len().isqrt();

    //p1
    let outer_square = get_outer_square(&light_to_connections, 0, 0);
    let all_squares = get_other_squares(&light_to_connections, &outer_square);
    println!("{:?}", all_squares.last());

    //p2
    for start_vertex in 0..=3 {
        for start_connection in 0..=1 {
            let outer_square =
                get_outer_square(&light_to_connections, start_vertex, start_connection);
            let all_squares = get_other_squares(&light_to_connections, &outer_square);

            let mut coords: HashMap<u32, (usize, usize)> = HashMap::new();
            for (s_i, square) in all_squares.iter().enumerate() {
                let mut square_coords = square_to_coords(square, matrix_size - 2 * s_i);

                // shift to outer square coord system
                for v in square_coords.values_mut() {
                    *v = (v.0 + s_i, v.1 + s_i);
                }
                coords.extend(square_coords);
            }

            let x_diff_1 = (coords[&1].0 as i32) - 47;
            let x_diff_2 = (coords[&2].0 as i32) - 29;
            let x_diff_3 = (coords[&3].0 as i32) - 56;
            let y_diff_1 = (coords[&1].1 as i32) - 30;
            let y_diff_2 = (coords[&2].1 as i32) - 59;
            let y_diff_3 = (coords[&3].1 as i32) - 35;

            if x_diff_1 == x_diff_2
                && x_diff_1 == x_diff_3
                && y_diff_1 == y_diff_2
                && y_diff_1 == y_diff_3
            {
                let res = coords[&2026];
                println!("{}, {}", res.0 as i32 - x_diff_1, res.1 as i32 - y_diff_1);
            }
        }
    }
}

fn get_outer_square(
    light_to_connections: &HashMap<u32, HashSet<u32>>,
    start_vertex: usize,
    start_connection: u8,
) -> Vec<u32> {
    let mut vertices: Vec<u32> = light_to_connections
        .iter()
        .filter(|(_, l)| l.len() == 2)
        .map(|(s, _)| *s)
        .collect();
    vertices.sort_unstable();

    vertices.rotate_left(start_vertex);

    let mut visited: HashSet<u32> = HashSet::new();
    let mut first_square: Vec<u32> = vec![];

    first_square.push(vertices[0]);
    visited.insert(vertices[0]);

    let start_vertex_connection = if start_connection == 0 {
        light_to_connections[&vertices[0]].iter().min().unwrap()
    } else {
        light_to_connections[&vertices[0]].iter().max().unwrap()
    };

    first_square.push(*start_vertex_connection);
    visited.insert(*start_vertex_connection);

    loop {
        let prev = first_square.iter().rev().nth(1).unwrap();
        let prev_connections = &light_to_connections[prev];

        let curr = first_square.last().unwrap();
        let curr_connections = &light_to_connections[curr];

        let mut next: Option<u32> = None;
        for l in curr_connections {
            if visited.contains(l) {
                continue;
            }

            if vertices.contains(curr) {
                next = Some(*l);
                break;
            }
            let candidate_connections = &light_to_connections[&l];

            if candidate_connections
                .intersection(&prev_connections)
                .count()
                == 1
            {
                next = Some(*l);
                break;
            }
        }

        match next {
            Some(v) => {
                first_square.push(v);
                visited.insert(v);
            }
            None => {
                break;
            }
        }
    }

    first_square
}

fn get_other_squares(
    light_to_connections: &HashMap<u32, HashSet<u32>>,
    outer_square: &Vec<u32>,
) -> Vec<Vec<u32>> {
    let mut all_squares: Vec<Vec<u32>> = vec![outer_square.clone()];
    let mut visited: HashSet<u32> = HashSet::from_iter(outer_square.clone());

    loop {
        let last_square = all_squares.last().unwrap();
        let mut next_square: Vec<u32> = vec![];
        for l in last_square {
            let next = &light_to_connections[l]
                .iter()
                .filter(|c| !visited.contains(c))
                .next();

            match next {
                Some(v) => {
                    next_square.push(**v);
                    visited.insert(**v);
                }
                None => {}
            }
        }

        all_squares.push(next_square.clone());

        if next_square.len() <= 1 {
            break;
        }
    }

    all_squares
}

fn square_to_coords(square: &Vec<u32>, square_size: usize) -> HashMap<u32, (usize, usize)> {
    let mut res: HashMap<u32, (usize, usize)> = HashMap::new();

    let mut i = 0;
    let mut j = 0;
    let mut side = 0;

    for (s_i, l) in square.iter().enumerate() {
        res.insert(*l, (i, j));

        if s_i != 0 && (s_i % (square_size - 1) == 0) {
            side += 1;
        }

        if side == 0 {
            //top
            j += 1;
        } else if side == 1 {
            //right
            i += 1;
        } else if side == 2 {
            //bottom
            j -= 1;
        } else {
            i -= 1;
        }
    }

    res
}
