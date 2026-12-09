use std::fs;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Dir {
    U,
    D,
    L,
    R,
}

impl Dir {
    fn delta(self) -> (isize, isize) {
        match self {
            Dir::U => (-1, 0),
            Dir::D => (1, 0),
            Dir::L => (0, -1),
            Dir::R => (0, 1),
        }
    }

    fn opposite(self) -> Dir {
        match self {
            Dir::U => Dir::D,
            Dir::D => Dir::U,
            Dir::L => Dir::R,
            Dir::R => Dir::L,
        }
    }
}

const ALL_DIRS: [Dir; 4] = [Dir::U, Dir::D, Dir::L, Dir::R];
const TRACES: [u8; 6] = [b'|', b'-', b'F', b'7', b'L', b'J'];

fn trace_dirs(ch: u8) -> Option<[Dir; 2]> {
    match ch {
        b'|' => Some([Dir::U, Dir::D]),
        b'-' => Some([Dir::L, Dir::R]),
        b'F' => Some([Dir::D, Dir::R]),
        b'7' => Some([Dir::D, Dir::L]),
        b'L' => Some([Dir::U, Dir::R]),
        b'J' => Some([Dir::U, Dir::L]),
        _ => None,
    }
}

fn base_time(ch: u8) -> u64 {
    match ch {
        b'|' => 2,
        b'-' => 3,
        b'F' => 5,
        b'7' => 7,
        b'L' => 11,
        b'J' => 13,
        _ => 0,
    }
}

fn can_connect_to(grid: &[Vec<u8>], r: usize, c: usize, dir: Dir) -> bool {
    let (dr, dc) = dir.delta();
    let nr = r as isize + dr;
    let nc = c as isize + dc;
    if nr < 0 || nc < 0 || nr >= grid.len() as isize || nc >= grid[0].len() as isize {
        return false;
    }
    let neighbor = grid[nr as usize][nc as usize];
    if neighbor == b'#' {
        return false;
    }
    if let Some(ndirs) = trace_dirs(neighbor) {
        return ndirs.contains(&dir.opposite());
    }
    true
}

fn must_connect_to(grid: &[Vec<u8>], r: usize, c: usize, dir: Dir) -> bool {
    let (dr, dc) = dir.delta();
    let nr = r as isize + dr;
    let nc = c as isize + dc;
    if nr < 0 || nc < 0 || nr >= grid.len() as isize || nc >= grid[0].len() as isize {
        return false;
    }
    let neighbor = grid[nr as usize][nc as usize];
    if let Some(ndirs) = trace_dirs(neighbor) {
        return ndirs.contains(&dir.opposite());
    }
    false
}

fn possible_shapes(grid: &[Vec<u8>], r: usize, c: usize) -> Vec<u8> {
    let cur = grid[r][c];
    if cur != b'.' {
        return if trace_dirs(cur).is_some() {
            vec![cur]
        } else {
            Vec::new()
        };
    }

    let mut valid = Vec::new();
    for &shape in &TRACES {
        let sdirs = trace_dirs(shape).unwrap();
        let mut ok = true;
        for &d in &ALL_DIRS {
            let has_d = sdirs.contains(&d);
            if has_d && !can_connect_to(grid, r, c, d) {
                ok = false;
                break;
            }
            if !has_d && must_connect_to(grid, r, c, d) {
                ok = false;
                break;
            }
        }
        if ok {
            valid.push(shape);
        }
    }
    valid
}

fn main() {
    let input = fs::read_to_string("input.txt").expect("failed to read input.txt");
    let mut grid: Vec<Vec<u8>> = input
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .map(|line| line.as_bytes().to_vec())
        .collect();

    if grid.is_empty() {
        println!("0");
        return;
    }

    let rows = grid.len();
    let cols = grid[0].len();

    loop {
        let mut changed = false;
        let snapshot = grid.clone();
        for r in 0..rows {
            for c in 0..cols {
                if snapshot[r][c] == b'.' {
                    let candidates = possible_shapes(&snapshot, r, c);
                    if candidates.len() == 1 {
                        grid[r][c] = candidates[0];
                        changed = true;
                    }
                }
            }
        }
        if !changed {
            break;
        }
    }

    let mut total: u64 = 0;
    for (r, row) in grid.iter().enumerate() {
        for (c, &ch) in row.iter().enumerate() {
            let bt = base_time(ch);
            if bt > 0 {
                let pos_factor = 1 + (r as u64) + 1000 * (c as u64);
                total += bt * pos_factor;
            }
        }
    }

    println!("{}", total);
}