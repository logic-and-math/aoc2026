use std::collections::HashMap;
use std::fs::File;
use std::io::{BufRead, BufReader};

fn p1(map: &Vec<Vec<bool>>) {
    let map_size = map.len();

    let mut n_sqares = 0;
    for i in 0..map_size {
        for j in 0..map_size {
            if map[i][j] == false {
                continue;
            }

            for distance in 1..map_size {
                let vertices = [
                    (i, j),
                    (i + distance, j),
                    (i, j + distance),
                    (i + distance, j + distance),
                ];

                let mut square_found = true;
                for (i, j) in vertices {
                    if i >= map_size || j >= map_size {
                        square_found = false;
                        break;
                    }

                    if map[i][j] == false {
                        square_found = false;
                        break;
                    }
                }

                if square_found {
                    n_sqares += 1;
                }
            }
        }
    }

    println!("{}", n_sqares);
}

fn distance(p1: &(usize, usize), p2: &(usize, usize)) -> usize {
    let dx = p1.0.abs_diff(p2.0);
    let dy = p1.1.abs_diff(p2.1);
    dx * dx + dy * dy
}

fn p2(map: &Vec<Vec<bool>>) {
    let mut trees: Vec<(usize, usize)> = vec![];

    for i in 0..map.len() {
        for j in 0..map.len() {
            if map[i][j] == true {
                trees.push((i, j));
            }
        }
    }

    let mut n_squares = 0;
    for i in 0..trees.len() {
        for j in i + 1..trees.len() {
            let d_ij = distance(&trees[i], &trees[j]);
            for k in j + 1..trees.len() {
                let d_ik = distance(&trees[i], &trees[k]);
                let d_jk = distance(&trees[j], &trees[k]);

                let mut distance_to_count: HashMap<usize, usize> = HashMap::new();

                for d in [d_ij, d_ik, d_jk] {
                    let e = distance_to_count.entry(d).or_insert(0);
                    *e += 1;
                }

                if distance_to_count.len() != 2 {
                    continue;
                }

                let side = *distance_to_count.keys().min().unwrap();
                let diag = *distance_to_count.keys().max().unwrap();

                //c^2 = a^2 + a^2 since its squared already its just diag = 2 side
                if 2 * side != diag {
                    continue;
                }

                for l in k + 1..trees.len() {
                    let mut distance_to_count = distance_to_count.clone();

                    let d_li = distance(&trees[l], &trees[i]);
                    let d_lj = distance(&trees[l], &trees[j]);
                    let d_lk = distance(&trees[l], &trees[k]);

                    for d in [d_li, d_lj, d_lk] {
                        let e = distance_to_count.entry(d).or_insert(0);
                        *e += 1;
                    }

                    if distance_to_count.len() != 2 {
                        continue;
                    }

                    if distance_to_count.get(&side) != Some(&4)
                        || distance_to_count.get(&diag) != Some(&2)
                    {
                        continue;
                    }

                    n_squares += 1;
                }
            }
        }
    }

    println!("{}", n_squares);
}
fn main() {
    let file = File::open("inputs/day_03").unwrap();

    let mut map: Vec<Vec<bool>> = vec![];

    let reader = BufReader::new(file);
    for line in reader.lines() {
        let mut map_row: Vec<bool> = vec![];

        let line = line.unwrap();
        for c in line.chars() {
            if c == '.' {
                map_row.push(false);
            } else {
                map_row.push(true);
            }
        }

        map.push(map_row);
    }

    p1(&map);
    p2(&map);
}
