use std::fs;

fn char_at(mut pos: u64, seed: &[u8], step_ends: &[u64]) -> u8 {
    let seed_len = seed.len() as u64;
    let mut step = step_ends.len();
    while step > 0 {
        let prev_len = if step == 1 {
            seed_len
        } else {
            step_ends[step - 2]
        };
        if pos >= prev_len {
            let offset = pos - prev_len;
            let k = step as u64;
            pos = 2 * k - 2 - offset;
        }
        step -= 1;
    }
    seed[pos as usize]
}

fn main() {
    let content = fs::read_to_string("input.txt").expect("Failed to read input.txt");
    let mut seed = String::new();
    let mut start: u64 = 0;
    let mut length: usize = 0;

    for line in content.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        if let Some(rest) = trimmed.strip_prefix("Seed:") {
            seed = rest.trim().to_string();
        } else if let Some(rest) = trimmed.strip_prefix("Password start:") {
            start = rest.trim().parse::<u64>().expect("Invalid password start") + 100_000_000_000_000;
        } else if let Some(rest) = trimmed.strip_prefix("Password length:") {
            length = rest.trim().parse().expect("Invalid password length");
        }
    }

    let seed_bytes = seed.as_bytes();
    let target_end = (start - 1) + length as u64;
    let mut cur_len = seed_bytes.len() as u64;
    let mut step: u64 = 1;
    let mut step_ends = Vec::new();

    while cur_len < target_end {
        cur_len += step;
        step_ends.push(cur_len);
        step += 1;
    }

    let mut out = Vec::with_capacity(length);
    for p in (start - 1)..target_end {
        out.push(char_at(p, seed_bytes, &step_ends));
    }

    println!("{}", String::from_utf8(out).expect("Invalid UTF-8"));
}