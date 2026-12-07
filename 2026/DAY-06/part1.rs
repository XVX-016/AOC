use std::collections::{HashMap, HashSet, VecDeque};
use std::fs;

fn main() {
    // Update the path if running outside the directory containing input.txt
    let input = fs::read_to_string("input.txt").expect("Failed to read input.txt");
    let center = find_grid_center(&input);
    println!("Middle light ID: {}", center);
}

fn find_grid_center(input: &str) -> usize {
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
    assert_eq!(n * n, total_nodes, "Graph does not form a square grid");
    assert_eq!(n % 2, 1, "Grid side length must be odd to have a single middle light");

    // In an N x N grid, the 4 corners are the only nodes with degree 2
    let corners: Vec<usize> = adj
        .iter()
        .filter(|(_, neighbors)| neighbors.len() == 2)
        .map(|(&node, _)| node)
        .collect();

    assert_eq!(corners.len(), 4, "Expected 4 corner nodes");

    // Run BFS from each corner and accumulate distances to every node
    let target_dist = n - 1;
    let mut valid_center_counts: HashMap<usize, usize> = HashMap::new();

    for &corner in &corners {
        let dists = bfs_distances(&adj, corner);
        for (node, dist) in dists {
            if dist == target_dist {
                *valid_center_counts.entry(node).or_insert(0) += 1;
            }
        }
    }

    // The center node is at Manhattan distance (N - 1) from all 4 corners
    valid_center_counts
        .into_iter()
        .find(|&(_, count)| count == 4)
        .map(|(node, _)| node)
        .expect("Could not determine center node")
}

fn bfs_distances(adj: &HashMap<usize, HashSet<usize>>, start: usize) -> HashMap<usize, usize> {
    let mut dists = HashMap::new();
    let mut queue = VecDeque::new();

    dists.insert(start, 0);
    queue.push_back(start);

    while let Some(curr) = queue.pop_front() {
        let d = dists[&curr];
        if let Some(neighbors) = adj.get(&curr) {
            for &next in neighbors {
                if !dists.contains_key(&next) {
                    dists.insert(next, d + 1);
                    queue.push_back(next);
                }
            }
        }
    }

    dists
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_example() {
        let example = "\
7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3";
        assert_eq!(find_grid_center(example), 6);
    }
}