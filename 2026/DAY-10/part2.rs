use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap, VecDeque};
use std::fs;

#[derive(Clone)]
struct Edge {
    to: usize,
    rev: usize,
    cap: i64,
    cost: i64,
}

struct MinCostMaxFlow {
    graph: Vec<Vec<Edge>>,
}

impl MinCostMaxFlow {
    fn new(n: usize) -> Self {
        Self {
            graph: vec![Vec::new(); n],
        }
    }

    fn add_edge(&mut self, from: usize, to: usize, cap: i64, cost: i64) {
        let rev_to = self.graph[to].len();
        let rev_from = self.graph[from].len();
        self.graph[from].push(Edge {
            to,
            rev: rev_to,
            cap,
            cost,
        });
        self.graph[to].push(Edge {
            to: from,
            rev: rev_from,
            cap: 0,
            cost: -cost,
        });
    }

    fn solve(&mut self, src: usize, sink: usize, max_flow: i64) -> (i64, i64) {
        let n = self.graph.len();
        let inf = i64::MAX / 4;
        let mut flow = 0;
        let mut cost = 0;

        while flow < max_flow {
            let mut dist = vec![inf; n];
            let mut in_queue = vec![false; n];
            let mut prev_node = vec![usize::MAX; n];
            let mut prev_edge = vec![0; n];
            let mut q = VecDeque::new();

            dist[src] = 0;
            q.push_back(src);
            in_queue[src] = true;

            while let Some(u) = q.pop_front() {
                in_queue[u] = false;
                for (ei, e) in self.graph[u].iter().enumerate() {
                    if e.cap > 0 && dist[u] + e.cost < dist[e.to] {
                        dist[e.to] = dist[u] + e.cost;
                        prev_node[e.to] = u;
                        prev_edge[e.to] = ei;
                        if !in_queue[e.to] {
                            q.push_back(e.to);
                            in_queue[e.to] = true;
                        }
                    }
                }
            }

            if dist[sink] == inf {
                break;
            }

            let mut add = max_flow - flow;
            let mut cur = sink;
            while cur != src {
                let p = prev_node[cur];
                let ei = prev_edge[cur];
                add = add.min(self.graph[p][ei].cap);
                cur = p;
            }

            flow += add;
            cost += add * dist[sink];

            cur = sink;
            while cur != src {
                let p = prev_node[cur];
                let ei = prev_edge[cur];
                let rev = self.graph[p][ei].rev;
                self.graph[p][ei].cap -= add;
                self.graph[cur][rev].cap += add;
                cur = p;
            }
        }

        (flow, cost)
    }
}

fn bfs_distances(grid: &[Vec<char>], start: (usize, usize)) -> Vec<Vec<usize>> {
    let rows = grid.len();
    let cols = grid[0].len();
    let mut dist = vec![vec![usize::MAX; cols]; rows];
    let mut q = VecDeque::new();
    dist[start.0][start.1] = 0;
    q.push_back(start);

    let dirs = [(1isize, 0isize), (-1, 0), (0, 1), (0, -1)];
    while let Some((r, c)) = q.pop_front() {
        for &(dr, dc) in &dirs {
            let nr = r as isize + dr;
            let nc = c as isize + dc;
            if nr >= 0 && nr < rows as isize && nc >= 0 && nc < cols as isize {
                let ur = nr as usize;
                let uc = nc as usize;
                if grid[ur][uc] != '#' && dist[ur][uc] == usize::MAX {
                    dist[ur][uc] = dist[r][c] + 1;
                    q.push_back((ur, uc));
                }
            }
        }
    }
    dist
}

fn solve_part1_region(grid: &[Vec<char>]) -> i64 {
    let rows = grid.len();
    let cols = grid[0].len();
    let mut robots = Vec::new();
    let mut shelters = Vec::new();

    for r in 0..rows {
        for c in 0..cols {
            match grid[r][c] {
                '@' => robots.push((r, c)),
                'S' => shelters.push((r, c)),
                _ => {}
            }
        }
    }

    let k = robots.len();
    if k == 0 {
        return 0;
    }

    let mut dist_matrix = vec![vec![i64::MAX / 4; shelters.len()]; k];
    for (ri, &rob) in robots.iter().enumerate() {
        let dist = bfs_distances(grid, rob);
        for (si, &(tr, tc)) in shelters.iter().enumerate() {
            if dist[tr][tc] != usize::MAX {
                dist_matrix[ri][si] = dist[tr][tc] as i64;
            }
        }
    }

    let n = 2 + k + shelters.len();
    let src = 0;
    let sink = 1;
    let mut mcmf = MinCostMaxFlow::new(n);

    for ri in 0..k {
        mcmf.add_edge(src, 2 + ri, 1, 0);
    }

    for si in 0..shelters.len() {
        mcmf.add_edge(2 + k + si, sink, 1, 0);
    }

    for ri in 0..k {
        for si in 0..shelters.len() {
            let d = dist_matrix[ri][si];
            if d < i64::MAX / 4 {
                mcmf.add_edge(2 + ri, 2 + k + si, 1, d);
            }
        }
    }

    let (flow, cost) = mcmf.solve(src, sink, k as i64);
    assert_eq!(flow, k as i64);
    cost
}

fn solve_part2_region(grid: &[Vec<char>]) -> usize {
    let rows = grid.len();
    let cols = grid[0].len();
    let mut robots = Vec::new();
    let mut shelters = Vec::new();
    let mut is_shelter = vec![vec![false; cols]; rows];

    for r in 0..rows {
        for c in 0..cols {
            match grid[r][c] {
                '@' => robots.push((r as u8, c as u8)),
                'S' => {
                    shelters.push((r, c));
                    is_shelter[r][c] = true;
                }
                _ => {}
            }
        }
    }

    let k = robots.len();
    if k == 0 {
        return 0;
    }

    let mut min_dist_to_any_shelter = vec![vec![usize::MAX; cols]; rows];
    for &sh in &shelters {
        let d = bfs_distances(grid, sh);
        for r in 0..rows {
            for c in 0..cols {
                if d[r][c] < min_dist_to_any_shelter[r][c] {
                    min_dist_to_any_shelter[r][c] = d[r][c];
                }
            }
        }
    }

    let heuristic = |state: &[(u8, u8)]| -> usize {
        let mut h = 0;
        for &(r, c) in state {
            let d = min_dist_to_any_shelter[r as usize][c as usize];
            if d > h {
                h = d;
            }
        }
        h
    };

    robots.sort_unstable();
    let start = robots;

    let mut open = BinaryHeap::new();
    let mut best_g: HashMap<Vec<(u8, u8)>, usize> = HashMap::new();

    let h0 = heuristic(&start);
    best_g.insert(start.clone(), 0);
    open.push(Reverse((h0, 0usize, start)));

    let dirs = [(-1isize, 0isize), (1, 0), (0, -1), (0, 1)];

    while let Some(Reverse((_f, g, state))) = open.pop() {
        if let Some(&recorded_g) = best_g.get(&state) {
            if g > recorded_g {
                continue;
            }
        }

        if state.iter().all(|&(r, c)| is_shelter[r as usize][c as usize]) {
            return g;
        }

        let next_g = g + 1;

        for &(dr, dc) in &dirs {
            let mut next_state = state.clone();
            let mut order: Vec<usize> = (0..k).collect();
            order.sort_by_key(|&i| {
                let (r, c) = next_state[i];
                -(r as isize * dr + c as isize * dc)
            });

            let mut moved_any = false;
            for idx in order {
                let (r, c) = next_state[idx];
                let nr = r as isize + dr;
                let nc = c as isize + dc;
                if nr >= 0 && nr < rows as isize && nc >= 0 && nc < cols as isize {
                    let ur = nr as usize;
                    let uc = nc as usize;
                    if grid[ur][uc] != '#' {
                        let target = (ur as u8, uc as u8);
                        if !next_state.contains(&target) {
                            next_state[idx] = target;
                            moved_any = true;
                        }
                    }
                }
            }

            if !moved_any {
                continue;
            }

            next_state.sort_unstable();

            let is_better = match best_g.get(&next_state) {
                Some(&prev_g) => next_g < prev_g,
                None => true,
            };

            if is_better {
                let h = heuristic(&next_state);
                best_g.insert(next_state.clone(), next_g);
                open.push(Reverse((next_g + h, next_g, next_state)));
            }
        }
    }

    unreachable!()
}

fn main() {
    let paths = [
        r"C:\Computing\AOC\2026\DAY-10\input.txt",
        "input.txt",
    ];
    let mut content = None;
    for p in &paths {
        if let Ok(s) = fs::read_to_string(p) {
            content = Some(s);
            break;
        }
    }
    let input = content.unwrap_or_default();

    let mut regions: Vec<Vec<Vec<char>>> = Vec::new();
    let mut current: Vec<Vec<char>> = Vec::new();

    for line in input.lines() {
        let trimmed = line.trim_end_matches('\r');
        if trimmed.trim().is_empty() {
            if !current.is_empty() {
                regions.push(current);
                current = Vec::new();
            }
        } else {
            current.push(trimmed.chars().collect());
        }
    }
    if !current.is_empty() {
        regions.push(current);
    }

    let mut p1_product: i128 = 1;
    let mut p2_product: u128 = 1;

    for region in &regions {
        p1_product *= solve_part1_region(region) as i128;
        p2_product *= solve_part2_region(region) as u128;
    }

    println!("Part 1: {}", p1_product);
    println!("Part 2: {}", p2_product);
}