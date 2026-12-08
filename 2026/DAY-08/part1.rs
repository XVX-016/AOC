use std::fs;

fn main() {
    let content = fs::read_to_string("input.txt").expect("Failed to read input.txt");
    let mut seed = String::new();
    let mut start: usize = 0;
    let mut length: usize = 0;

    for line in content.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        if let Some(rest) = trimmed.strip_prefix("Seed:") {
            seed = rest.trim().to_string();
        } else if let Some(rest) = trimmed.strip_prefix("Password start:") {
            start = rest.trim().parse().expect("Invalid password start");
        } else if let Some(rest) = trimmed.strip_prefix("Password length:") {
            length = rest.trim().parse().expect("Invalid password length");
        }
    }

    let mut s: Vec<char> = seed.chars().collect();
    let target_len = start.saturating_sub(1) + length;
    let mut step: usize = 1;

    while s.len() < target_len {
        let begin = step - 1;
        let end = begin + step;
        let slice = &s[begin..end];
        let mut rev_part: Vec<char> = slice.iter().copied().collect();
        rev_part.reverse();
        s.extend(rev_part);
        step += 1;
    }

    let password: String = s[(start - 1)..(start - 1 + length)].iter().collect();
    println!("{}", password);
}