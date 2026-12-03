use std::fs;

fn count_squares(grid: &[Vec<u8>]) -> usize {
    let rows = grid.len();
    if rows == 0 {
        return 0;
    }

    let mut total = 0;

    for r in 0..rows {
        let tree_cols: Vec<usize> = grid[r]
            .iter()
            .enumerate()
            .filter_map(|(c, &b)| if b == b'#' { Some(c) } else { None })
            .collect();

        for i in 0..tree_cols.len() {
            let c1 = tree_cols[i];
            for &c2 in &tree_cols[i + 1..] {
                let d = c2 - c1;
                let r2 = r + d;
                if r2 < rows && grid[r2].get(c1) == Some(&b'#') && grid[r2].get(c2) == Some(&b'#') {
                    total += 1;
                }
            }
        }
    }

    total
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

    println!("{}", count_squares(&grid));
}