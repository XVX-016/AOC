
use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap, VecDeque};
use std::fs;

const N: usize = 19;
const INF: u64 = u64::MAX / 4;
const PORTS: [(usize, usize); 4] = [(0, 9), (9, 18), (18, 9), (9, 0)];

#[derive(Clone)]
struct Room {
    layout: Vec<usize>,
    maze: Vec<Vec<u8>>,
}

fn base_dist(maze: &[Vec<u8>]) -> [[u64; 4]; 4] {
    let mut result = [[INF; 4]; 4];

    for (i, &(sr, sc)) in PORTS.iter().enumerate() {
        let mut dist = vec![INF; N * N];
        let mut q = VecDeque::new();

        dist[sr * N + sc] = 0;
        q.push_back((sr, sc));

        while let Some((r, c)) = q.pop_front() {
            let d = dist[r * N + c] + 1;

            for (dr, dc) in [(1isize, 0isize), (-1, 0), (0, 1), (0, -1)] {
                let nr = r as isize + dr;
                let nc = c as isize + dc;

                if nr < 0 || nc < 0 || nr >= N as isize || nc >= N as isize {
                    continue;
                }

                let nr = nr as usize;
                let nc = nc as usize;
                let p = nr * N + nc;

                if maze[nr][nc] == b'.' && dist[p] == INF {
                    dist[p] = d;
                    q.push_back((nr, nc));
                }
            }
        }

        for (j, &(r, c)) in PORTS.iter().enumerate() {
            result[i][j] = dist[r * N + c];
        }
    }

    result
}

fn compose(layout: &[usize], prev: &[[[u64; 4]; 4]]) -> [[u64; 4]; 4] {
    let count = N * N * 4;
    let mut adj = vec![Vec::<(usize, u64)>::new(); count];

    for r in 0..N {
        for c in 0..N {
            let off = (r * N + c) * 4;
            let d = &prev[layout[r * N + c]];

            for a in 0..4 {
                for b in 0..4 {
                    if a != b && d[a][b] != INF {
                        adj[off + a].push((off + b, d[a][b]));
                    }
                }
            }

            if c + 1 < N {
                let a = off + 1;
                let b = (r * N + c + 1) * 4 + 3;

                adj[a].push((b, 1));
                adj[b].push((a, 1));
            }

            if r + 1 < N {
                let a = off + 2;
                let b = ((r + 1) * N + c) * 4;

                adj[a].push((b, 1));
                adj[b].push((a, 1));
            }
        }
    }

    let outer = [
        (9 * 4),
        (9 * N + 18) * 4 + 1,
        (18 * N + 9) * 4 + 2,
        (9 * N) * 4 + 3,
    ];

    let mut result = [[INF; 4]; 4];

    for i in 0..4 {
        let mut dist = vec![INF; count];
        let mut heap = BinaryHeap::new();

        dist[outer[i]] = 0;
        heap.push((Reverse(0u64), outer[i]));

        while let Some((Reverse(d), u)) = heap.pop() {
            if d != dist[u] {
                continue;
            }

            for &(v, w) in &adj[u] {
                let nd = d + w;

                if nd < dist[v] {
                    dist[v] = nd;
                    heap.push((Reverse(nd), v));
                }
            }
        }

        for j in 0..4 {
            result[i][j] = dist[outer[j]];
        }
    }

    result
}

fn main() {
    let input = fs::read_to_string(
        r"C:\Computing\AOC\2026\DAY-12\input.txt"
    ).unwrap();

    let lines: Vec<&str> = input
        .lines()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .collect();

    let mut ids = HashMap::new();

    for line in &lines {
        if line.starts_with("Room \"") {
            let ch = line.chars().nth(6).unwrap();
            let next = ids.len();
            ids.entry(ch).or_insert(next);
        }
    }

    let mut rooms = vec![
        Room {
            layout: Vec::new(),
            maze: Vec::new()
        };
        ids.len()
    ];

    let mut i = 0;

    while i < lines.len() {
        if !lines[i].starts_with("Room \"") {
            i += 1;
            continue;
        }

        let ch = lines[i].chars().nth(6).unwrap();
        let id = ids[&ch];

        let layout = lines[i + 1..i + 1 + N]
            .iter()
            .flat_map(|s| s.chars().map(|c| ids[&c]))
            .collect();

        let maze = lines[i + 1 + N..i + 1 + 2 * N]
            .iter()
            .map(|s| s.as_bytes().to_vec())
            .collect();

        rooms[id] = Room { layout, maze };

        i += 1 + 2 * N;
    }

    let mut dist: Vec<[[u64; 4]; 4]> = rooms
        .iter()
        .map(|r| base_dist(&r.maze))
        .collect();

    for _ in 0..9 {
        dist = rooms
            .iter()
            .map(|r| compose(&r.layout, &dist))
            .collect();
    }

    let t = ids[&'T'];

    println!("{}", dist[t][3][1]);
}
