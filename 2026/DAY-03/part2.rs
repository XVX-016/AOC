use std::collections::HashSet;
use std::fs;

fn count_all_squares(grid: &[Vec<u8>]) -> usize {
    let mut trees_vec: Vec<(isize, isize)> = Vec::new();
    let mut trees_set: HashSet<(isize, isize)> = HashSet::new();

    for (r, row) in grid.iter().enumerate() {
        for (c, &b) in row.iter().enumerate() {
            if b == b'#' {
                let pt = (r as isize, c as isize);
                trees_vec.push(pt);
                trees_set.insert(pt);
            }
        }
    }

    let n = trees_vec.len();
    let mut directed_edge_matches = 0usize;

    for i in 0..n {
        let (r1, c1) = trees_vec[i];
        for j in 0..n {
            if i == j {
                continue;
            }
            let (r2, c2) = trees_vec[j];
            let dr = r2 - r1;
            let dc = c2 - c1;

            let p3 = (r1 - dc, c1 + dr);
            let p4 = (r2 - dc, c2 + dr);
            if trees_set.contains(&p3) && trees_set.contains(&p4) {
                directed_edge_matches += 1;
            }
        }
    }

    directed_edge_matches / 4
}

fn main() {
    let input = fs::read_to_string("input.txt")
        .or_else(|_| fs::read_to_string("DAY-03/input.txt"))
        .expect("Failed to read input.txt");

    let grid: Vec<Vec<u8>> = input
        .lines()
        .map(|line| line.trim().as_bytes().to_vec())
        .filter(|row| !row.is_empty())
        .collect();

    println!("{}", count_all_squares(&grid));
}