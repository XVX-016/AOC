use std::collections::VecDeque;
use std::fs;
use std::io::{self, Write};

const DIRS: [(isize, isize, u8); 4] = [(-1, 0, 1), (1, 0, 2), (0, -1, 4), (0, 1, 8)];
const SHAPES: [u8; 6] = [3, 12, 10, 6, 9, 5];

fn mask_of(ch: u8) -> u8 {
    match ch {
        b'|' => 3,
        b'-' => 12,
        b'F' => 10,
        b'7' => 6,
        b'L' => 9,
        b'J' => 5,
        _ => 0,
    }
}

fn time_of(mask: u8) -> u64 {
    match mask {
        3 => 2,
        12 => 3,
        10 => 5,
        6 => 7,
        9 => 11,
        5 => 13,
        _ => 0,
    }
}

fn opp(bit: u8) -> u8 {
    match bit {
        1 => 2,
        2 => 1,
        4 => 8,
        8 => 4,
        _ => 0,
    }
}

fn propagate(yes: &mut [Vec<u8>], no: &mut [Vec<u8>], wall: &[Vec<bool>]) -> bool {
    let (r, c) = (yes.len(), yes[0].len());
    loop {
        let mut changed = false;
        for i in 0..r {
            for j in 0..c {
                if wall[i][j] {
                    continue;
                }
                if (yes[i][j] & no[i][j]) != 0 {
                    return false;
                }
                let y = yes[i][j].count_ones();
                let n = no[i][j].count_ones();
                if y > 2 || n > 2 {
                    return false;
                }
                if y == 2 {
                    let rem = (!yes[i][j]) & 15;
                    if (no[i][j] & rem) != rem {
                        no[i][j] |= rem;
                        changed = true;
                    }
                }
                if n == 2 {
                    let rem = (!no[i][j]) & 15;
                    if (yes[i][j] & rem) != rem {
                        yes[i][j] |= rem;
                        changed = true;
                    }
                }
                for &(dr, dc, bit) in &DIRS {
                    let ni = i.wrapping_add_signed(dr);
                    let nj = j.wrapping_add_signed(dc);
                    let oob = ni >= r || nj >= c || wall[ni][nj];
                    if (yes[i][j] & bit) != 0 {
                        if oob || (no[ni][nj] & opp(bit)) != 0 {
                            return false;
                        }
                        if (yes[ni][nj] & opp(bit)) == 0 {
                            yes[ni][nj] |= opp(bit);
                            changed = true;
                        }
                    } else if (no[i][j] & bit) != 0 {
                        if !oob {
                            if (yes[ni][nj] & opp(bit)) != 0 {
                                return false;
                            }
                            if (no[ni][nj] & opp(bit)) == 0 {
                                no[ni][nj] |= opp(bit);
                                changed = true;
                            }
                        }
                    } else if oob {
                        no[i][j] |= bit;
                        changed = true;
                    }
                }
                let mut valid = 0u8;
                let mut only = 0u8;
                for &s in &SHAPES {
                    if (s & yes[i][j]) == yes[i][j] && (s & no[i][j]) == 0 {
                        valid += 1;
                        only = s;
                    }
                }
                if valid == 0 {
                    return false;
                }
                if valid == 1 {
                    let ny = only & !yes[i][j];
                    let nn = (!only & 15) & !no[i][j];
                    if ny != 0 {
                        yes[i][j] |= ny;
                        changed = true;
                    }
                    if nn != 0 {
                        no[i][j] |= nn;
                        changed = true;
                    }
                }
            }
        }
        if !changed {
            return true;
        }
    }
}

fn can_reach_all(yes: &[Vec<u8>], no: &[Vec<u8>], wall: &[Vec<bool>], total: usize) -> bool {
    let (r, c) = (yes.len(), yes[0].len());
    let mut start = None;
    for i in 0..r {
        for j in 0..c {
            if !wall[i][j] {
                start = Some((i, j));
                break;
            }
        }
        if start.is_some() {
            break;
        }
    }
    let Some((sr, sc)) = start else {
        return total == 0;
    };

    let mut vis = vec![vec![false; c]; r];
    let mut q = VecDeque::new();
    vis[sr][sc] = true;
    q.push_back((sr, sc));
    let mut seen = 1usize;

    while let Some((cr, cc)) = q.pop_front() {
        for &(dr, dc, bit) in &DIRS {
            if (no[cr][cc] & bit) != 0 {
                continue;
            }
            let nr = cr.wrapping_add_signed(dr);
            let nc = cc.wrapping_add_signed(dc);
            if nr < r && nc < c && !wall[nr][nc] && !vis[nr][nc] && (no[nr][nc] & opp(bit)) == 0 {
                vis[nr][nc] = true;
                seen += 1;
                q.push_back((nr, nc));
            }
        }
    }

    seen == total
}

fn loops_ok(yes: &[Vec<u8>], total: usize, complete: bool) -> bool {
    let (r, c) = (yes.len(), yes[0].len());
    let mut vis = vec![vec![false; c]; r];
    let mut closed = 0usize;

    for i in 0..r {
        for j in 0..c {
            if yes[i][j].count_ones() != 2 || vis[i][j] {
                continue;
            }
            let (mut cr, mut cc) = (i, j);
            let mut prev = (usize::MAX, usize::MAX);
            let mut len = 0usize;
            loop {
                vis[cr][cc] = true;
                len += 1;
                let mut nxt = None;
                for &(dr, dc, bit) in &DIRS {
                    if (yes[cr][cc] & bit) != 0 {
                        let nr = cr.wrapping_add_signed(dr);
                        let nc = cc.wrapping_add_signed(dc);
                        if nr < r && nc < c && (nr, nc) != prev && (yes[nr][nc] & opp(bit)) != 0 {
                            nxt = Some((nr, nc));
                            break;
                        }
                    }
                }
                let Some((nr, nc)) = nxt else { break };
                if (nr, nc) == (i, j) {
                    if len < total {
                        return false;
                    }
                    closed += 1;
                    break;
                }
                if vis[nr][nc] {
                    break;
                }
                prev = (cr, cc);
                (cr, cc) = (nr, nc);
            }
        }
    }
    !complete || closed == 1
}

fn dfs(
    yes: &mut Vec<Vec<u8>>,
    no: &mut Vec<Vec<u8>>,
    wall: &[Vec<bool>],
    total: usize,
) -> bool {
    let sy = yes.clone();
    let sn = no.clone();
    if !propagate(yes, no, wall)
        || !loops_ok(yes, total, false)
        || !can_reach_all(yes, no, wall, total)
    {
        *yes = sy;
        *no = sn;
        return false;
    }

    let (r, c) = (yes.len(), yes[0].len());
    let mut best: Option<(usize, usize, bool, Vec<u8>)> = None;

    for i in 0..r {
        for j in 0..c {
            if wall[i][j] || yes[i][j].count_ones() == 2 {
                continue;
            }
            let cands: Vec<u8> = SHAPES
                .iter()
                .copied()
                .filter(|&s| (s & yes[i][j]) == yes[i][j] && (s & no[i][j]) == 0)
                .collect();
            if cands.is_empty() {
                *yes = sy;
                *no = sn;
                return false;
            }
            let touches_yes = DIRS.iter().any(|&(dr, dc, _)| {
                let ni = i.wrapping_add_signed(dr);
                let nj = j.wrapping_add_signed(dc);
                ni < r && nj < c && !wall[ni][nj] && yes[ni][nj] != 0
            });
            let better = match &best {
                None => true,
                Some(b) => (cands.len(), !touches_yes) < (b.3.len(), !b.2),
            };
            if better {
                best = Some((i, j, touches_yes, cands));
            }
        }
    }

    let Some((i, j, _, cands)) = best else {
        if loops_ok(yes, total, true) {
            return true;
        }
        *yes = sy;
        *no = sn;
        return false;
    };

    for cand in cands {
        yes[i][j] = cand;
        no[i][j] = (!cand) & 15;
        if dfs(yes, no, wall, total) {
            return true;
        }
    }

    *yes = sy;
    *no = sn;
    false
}

fn main() {
    let path = if fs::metadata("input.txt").is_ok() {
        "input.txt".to_string()
    } else {
        r"c:\Computing\AOC\2026\DAY-09\input.txt".to_string()
    };
    let content = fs::read_to_string(&path).expect("failed to read input.txt");
    let grid: Vec<Vec<u8>> = content
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(|l| l.as_bytes().to_vec())
        .collect();

    let (r, c) = (grid.len(), grid[0].len());
    let mut yes = vec![vec![0u8; c]; r];
    let mut no = vec![vec![0u8; c]; r];
    let mut wall = vec![vec![false; c]; r];
    let mut total = 0usize;

    for i in 0..r {
        for j in 0..c {
            if grid[i][j] == b'#' {
                wall[i][j] = true;
            } else {
                total += 1;
                let m = mask_of(grid[i][j]);
                if m != 0 {
                    yes[i][j] = m;
                    no[i][j] = (!m) & 15;
                }
            }
        }
    }

    if !dfs(&mut yes, &mut no, &wall, total) {
        eprintln!("no solution");
        return;
    }

    let ans: u64 = (0..r)
        .flat_map(|i| (0..c).map(move |j| (i, j)))
        .filter(|&(i, j)| !wall[i][j])
        .map(|(i, j)| time_of(yes[i][j]) * (1 + i as u64 + 1000 * j as u64))
        .sum();

    let _ = writeln!(io::stdout(), "{ans}");
    let _ = io::stdout().flush();
}