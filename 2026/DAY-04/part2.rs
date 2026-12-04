use std::fs;

fn min_instructions(barcode: &[u8]) -> usize {
    let len = barcode.len();
    if len == 0 {
        return 0;
    }

    for k in 1..=len {
        let mut slot_color = vec![None::<u8>; k];
        let mut valid = true;

        for (i, &ch) in barcode.iter().enumerate() {
            if ch == b'?' {
                continue;
            }
            let slot = i % k;
            match slot_color[slot] {
                None => slot_color[slot] = Some(ch),
                Some(prev) if prev == ch => {}
                Some(_) => {
                    valid = false;
                    break;
                }
            }
        }

        if valid {
            return k;
        }
    }

    len
}

fn main() {
    let input = fs::read_to_string("input.txt")
        .or_else(|_| fs::read_to_string("DAY-04/input.txt"))
        .expect("Failed to read input.txt");

    let single_barcode: Vec<u8> = input
        .bytes()
        .filter(|b| !b.is_ascii_whitespace())
        .collect();

    println!("{}", min_instructions(&single_barcode));
}