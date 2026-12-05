use std::collections::{HashSet, VecDeque};
use std::fs;

#[derive(Clone, Copy)]
enum Button {
    Append(u64),
    Mul(u64),
    Div(u64),
    Replace(u8, u8),
    Oct,
    Bksp,
}

fn parse_button(tok: &str) -> Option<Button> {
    let inner = tok.trim().strip_prefix('[')?.strip_suffix(']')?;
    if inner == "oct" {
        Some(Button::Oct)
    } else if inner == "bksp" {
        Some(Button::Bksp)
    } else if let Some(rest) = inner.strip_prefix('*') {
        Some(Button::Mul(rest.parse().ok()?))
    } else if let Some(rest) = inner.strip_prefix('/') {
        Some(Button::Div(rest.parse().ok()?))
    } else if let Some((a, b)) = inner.split_once("->") {
        let a_digit: u8 = a.parse().ok()?;
        let b_digit: u8 = b.parse().ok()?;
        if a_digit < 10 && b_digit < 10 {
            Some(Button::Replace(a_digit, b_digit))
        } else {
            None
        }
    } else {
        Some(Button::Append(inner.parse().ok()?))
    }
}

fn press(val: u64, btn: Button) -> u64 {
    match btn {
        Button::Append(a) => {
            if val == 0 {
                a
            } else {
                let scale = if a == 0 {
                    10
                } else {
                    let mut s = 1u64;
                    let mut tmp = a;
                    while tmp > 0 {
                        s *= 10;
                        tmp /= 10;
                    }
                    s
                };
                val.saturating_mul(scale).saturating_add(a)
            }
        }
        Button::Mul(a) => val.saturating_mul(a),
        Button::Div(a) => {
            if a == 0 {
                0
            } else {
                val / a
            }
        }
        Button::Replace(a, b) => {
            if val == 0 {
                return if a == 0 { b as u64 } else { 0 };
            }
            let a_char = char::from(b'0' + a);
            let b_char = char::from(b'0' + b);
            val.to_string()
                .chars()
                .map(|c| if c == a_char { b_char } else { c })
                .collect::<String>()
                .parse()
                .unwrap_or(0)
        }
        Button::Oct => format!("{:o}", val).parse().unwrap_or(0),
        Button::Bksp => val / 10,
    }
}

fn main() {
    let path = r"c:\Computing\AOC\2026\DAY-05\input.txt";
    let content = fs::read_to_string(path).unwrap_or_default();

    let mut buttons = Vec::new();
    let mut start = 0;
    while let Some(open_rel) = content[start..].find('[') {
        let open_idx = start + open_rel;
        if let Some(close_rel) = content[open_idx..].find(']') {
            let close_idx = open_idx + close_rel + 1;
            if let Some(btn) = parse_button(&content[open_idx..close_idx]) {
                buttons.push(btn);
            }
            start = close_idx;
        } else {
            break;
        }
    }

    let mut visited: HashSet<u64> = HashSet::from([0]);
    let mut queue: VecDeque<u64> = VecDeque::from([0]);

    while let Some(val) = queue.pop_front() {
        for &btn in &buttons {
            let next_val = press(val, btn);
            if next_val <= 9999 && visited.insert(next_val) {
                queue.push_back(next_val);
            }
        }
    }

    let sum: u128 = visited.into_iter().map(|x| x as u128).sum();
    println!("{}", sum);
}