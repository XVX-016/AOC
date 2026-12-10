use std::collections::{HashMap, VecDeque};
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

fn solve_region(grid: &[Vec<char>]) -> i64 {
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
    let dirs = [(1isize, 0isize), (-1, 0), (0, 1), (0, -1)];

    for (ri, &(sr, sc)) in robots.iter().enumerate() {
        let mut dist = vec![vec![usize::MAX; cols]; rows];
        let mut q = VecDeque::new();
        dist[sr][sc] = 0;
        q.push_back((sr, sc));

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

    let mut total_product: i128 = 1;
    let mut region_costs: HashMap<usize, i64> = HashMap::new();

    for (idx, region) in regions.iter().enumerate() {
        let min_steps = solve_region(region);
        region_costs.insert(idx, min_steps);
        total_product *= min_steps as i128;
    }

    println!("{}", total_product);
}