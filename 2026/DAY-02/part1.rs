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

fn total_distance(program: &str) -> Result<u64, String> {
    let mut current: usize = 0; // Starts at 'r' (index 0)
    let mut distance: u64 = 0;

    for ch in program.chars().filter(|c| !c.is_whitespace()) {
        let target = color_index(ch)?;
        let diff = (target + 6 - current) % 6;
        let step = if diff == 0 { 6 } else { diff };
        distance += step as u64;
        current = target;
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

    match total_distance(&content) {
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
        assert_eq!(total_distance("obbvb").unwrap(), 16);
        assert_eq!(total_distance("roygbv").unwrap(), 11);
        assert_eq!(total_distance("vbgyor").unwrap(), 30);
        assert_eq!(total_distance("vvvvvv").unwrap(), 35);
    }
}