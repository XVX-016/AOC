use std::collections::{HashMap, HashSet};
use std::fs;

fn main() {
    let input = fs::read_to_string("input.txt").expect("Failed to read input.txt");
    let (x, y) = solve_part2(&input, (47, 30), (29, 59), (56, 35), 2026);
    println!("Coordinates of light 2026: {},{}", x, y);
}

fn solve_part2(
    input: &str,
    p1_world: (i64, i64),
    p2_world: (i64, i64),
    p3_world: (i64, i64),
    target_id: usize,
) -> (i64, i64) {
    let mut adj: HashMap<usize, HashSet<usize>> = HashMap::new();

    for line in input.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let (left, right) = line.split_once('-').expect("Invalid line format");
        let u: usize = left.trim().parse().expect("Invalid node ID");
        for part in right.split(',') {
            let v: usize = part.trim().parse().expect("Invalid neighbor ID");
            adj.entry(u).or_default().insert(v);
            adj.entry(v).or_default().insert(u);
        }
    }

    let total_nodes = adj.len();
    let n = (total_nodes as f64).sqrt().round() as usize;
    assert_eq!(n * n, total_nodes, "Graph is not a square grid");

    let mut grid = vec![vec![0usize; n]; n];
    let mut placed: HashSet<usize> = HashSet::with_capacity(total_nodes);

    // 1. Place top-left corner at (0, 0) and its two neighbors at (0, 1) and (1, 0)
    let start_corner = *adj
        .iter()
        .find(|(_, neighbors)| neighbors.len() == 2)
        .map(|(node, _)| node)
        .expect("No corner found");

    let start_neighbors: Vec<usize> = adj[&start_corner].iter().copied().collect();
    grid[0][0] = start_corner;
    grid[0][1] = start_neighbors[0];
    grid[1][0] = start_neighbors[1];
    placed.insert(grid[0][0]);
    placed.insert(grid[0][1]);
    placed.insert(grid[1][0]);

    // 2. Fill top row (r = 0, c = 2..n)
    for c in 2..n {
        let prev = grid[0][c - 1];
        let next = *adj[&prev]
            .iter()
            .find(|&&cand| !placed.contains(&cand) && adj[&cand].len() <= 3)
            .expect("Failed to extend top row");
        grid[0][c] = next;
        placed.insert(next);
    }

    // 3. Fill remaining rows (r = 1..n, c = 0..n)
    for r in 1..n {
        if r > 1 {
            let above = grid[r - 1][0];
            let next = *adj[&above]
                .iter()
                .find(|&&cand| !placed.contains(&cand) && adj[&cand].len() <= 3)
                .expect("Failed to extend left column");
            grid[r][0] = next;
            placed.insert(next);
        }

        for c in 1..n {
            let left = grid[r][c - 1];
            let above = grid[r - 1][c];
            let next = *adj[&left]
                .iter()
                .find(|&&cand| !placed.contains(&cand) && adj[&above].contains(&cand))
                .expect("Failed to place interior/edge cell");
            grid[r][c] = next;
            placed.insert(next);
        }
    }

    // Map each light ID to its canonical (r, c) coordinate
    let mut coords: HashMap<usize, (i64, i64)> = HashMap::with_capacity(total_nodes);
    for (r, row) in grid.iter().enumerate() {
        for (c, &id) in row.iter().enumerate() {
            coords.insert(id, (r as i64, c as i64));
        }
    }

    // 4. Solve affine transformation:
    //    X = a * r + b * c + tx
    //    Y = d * r + e * c + ty
    let (r1, c1) = coords[&1];
    let (r2, c2) = coords[&2];
    let (r3, c3) = coords[&3];

    let dr2 = r2 - r1;
    let dc2 = c2 - c1;
    let dr3 = r3 - r1;
    let dc3 = c3 - c1;

    let det = dr2 * dc3 - dc2 * dr3;
    assert_ne!(det, 0, "Anchor lights 1, 2, and 3 are collinear");

    let dx2 = p2_world.0 - p1_world.0;
    let dx3 = p3_world.0 - p1_world.0;
    let dy2 = p2_world.1 - p1_world.1;
    let dy3 = p3_world.1 - p1_world.1;

    let a = (dx2 * dc3 - dc2 * dx3) / det;
    let b = (dr2 * dx3 - dx2 * dr3) / det;
    let tx = p1_world.0 - (a * r1 + b * c1);

    let d = (dy2 * dc3 - dc2 * dy3) / det;
    let e = (dr2 * dy3 - dy2 * dr3) / det;
    let ty = p1_world.1 - (d * r1 + e * c1);

    // 5. Transform target light ID
    let (rt, ct) = coords[&target_id];
    (a * rt + b * ct + tx, d * rt + e * ct + ty)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part2_example() {
        let example = "\
7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3";
        assert_eq!(
            solve_part2(example, (11, 20), (10, 22), (12, 20), 7),
            (12, 22)
        );
    }
}