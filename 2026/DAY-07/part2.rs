use std::collections::HashMap;
use std::fs;

fn main() {
    let input = fs::read_to_string("input.txt").unwrap();
    let input: &'static str = Box::leak(input.into_boxed_str());
    let mut ids: HashMap<&str, usize> = HashMap::new();
    let mut get_id = |s: &'static str| {
        let next = ids.len();
        *ids.entry(s).or_insert(next)
    };

    let mut eqs = Vec::new();
    for line in input.lines().filter(|l| !l.trim().is_empty()) {
        let t: Vec<&str> = line.split_whitespace().collect();
        let u = get_id(t[0]);
        match t[2] {
            "at" => {
                let (x, y) = t[3].split_once(',').unwrap();
                eqs.push((vec![(u, 1.0)], x.parse().unwrap(), y.parse().unwrap()));
            }
            "between" => {
                let (a, b) = (get_id(t[3]), get_id(t[5]));
                eqs.push((vec![(u, 2.0), (a, -1.0), (b, -1.0)], 0.0, 0.0));
            }
            off => {
                let (dx, dy) = off.split_once(',').unwrap();
                let v = get_id(t[4]);
                eqs.push((vec![(u, 1.0), (v, -1.0)], dx.parse().unwrap(), dy.parse().unwrap()));
            }
        }
    }

    let n = ids.len();
    let mut m = vec![vec![0.0_f64; n + 2]; eqs.len()];
    for (r, (terms, bx, by)) in eqs.into_iter().enumerate() {
        for (c, w) in terms { m[r][c] += w; }
        m[r][n] = bx;
        m[r][n + 1] = by;
    }

    let mut row = 0;
    let mut piv = vec![None; n];
    for col in 0..n {
        let Some(sel) = (row..m.len()).max_by(|&a, &b| m[a][col].abs().total_cmp(&m[b][col].abs())) else { break };
        if m[sel][col].abs() < 1e-9 { continue; }
        m.swap(row, sel);
        let div = m[row][col];
        for c in col..n + 2 { m[row][c] /= div; }
        for r in 0..m.len() {
            if r != row && m[r][col].abs() > 1e-12 {
                let f = m[r][col];
                for c in col..n + 2 { m[r][c] -= f * m[row][c]; }
            }
        }
        piv[col] = Some(row);
        row += 1;
    }

    let r = piv[ids["X"]].unwrap();
    println!("{},{}", m[r][n].round() as i64, m[r][n + 1].round() as i64);
}