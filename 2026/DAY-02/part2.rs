use std::env;
use std::fs;
use std::path::PathBuf;

fn color_index(c: char) -> Result<usize, String> {
    match c {
        'r' => Ok(0),
        'o' => Ok(1),
        'y' => Ok(2),
        'g' => Ok(3),
        'b' => Ok(4),
        'v' => Ok(5),
        _ => Err(format!("Invalid waypoint color: '{c}'")),
    }
}

fn max_rearranged_distance(program: &str) -> Result<u64, String> {
    let mut counts = [0usize; 6];
    let mut total_steps = 0usize;

    for ch in program.chars().filter(|c| !c.is_whitespace()) {
        let idx = color_index(ch)?;
        counts[idx] += 1;
        total_steps += 1;
    }

    let mut current: usize = 0; // Starts at 'r' (index 0)
    let mut distance: u64 = 0;

    for _ in 0..total_steps {
        // Check distances 6 down to 1; since each distance 1..=6 maps to a unique
        // color (current + dist) % 6, there are never ties in distance.
        for dist in (1..=6).rev() {
            let candidate = (current + dist) % 6;
            if counts[candidate] > 0 {
                counts[candidate] -= 1;
                distance += dist as u64;
                current = candidate;
                break;
            }
        }
    }

    Ok(distance)
}

fn resolve_input_path() -> PathBuf {
    if let Some(arg_path) = env::args().nth(1) {
        return PathBuf::from(arg_path);
    }

    let default_path = PathBuf::from(r"C:\Computing\AOC\2026\DAY-02\input.txt");
    if default_path.exists() {
        default_path
    } else {
        PathBuf::from("input.txt")
    }
}

fn main() {
    let path = resolve_input_path();
    let content = fs::read_to_string(&path).unwrap_or_else(|err| {
        eprintln!("Failed to read '{}': {err}", path.display());
        std::process::exit(1);
    });

    match max_rearranged_distance(&content) {
        Ok(answer) => println!("{answer}"),
        Err(err) => {
            eprintln!("Error: {err}");
            std::process::exit(1);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn examples_from_prompt() {
        assert_eq!(max_rearranged_distance("rybryb").unwrap(), 32);
        assert_eq!(max_rearranged_distance("vrvbvg").unwrap(), 33);
        assert_eq!(max_rearranged_distance("groovyyoyo").unwrap(), 55);
        assert_eq!(max_rearranged_distance("roygbvroygbvroygbv").unwrap(), 103);
    }
}