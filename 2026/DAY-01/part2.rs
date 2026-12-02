use std::collections::HashMap;
use std::env;
use std::fs;
use std::path::PathBuf;

fn bottom_three_product(input: &str) -> Result<i128, String> {
    let mut counts: HashMap<i128, usize> = HashMap::new();

    for (idx, line) in input.lines().enumerate() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let id: i128 = trimmed
            .parse()
            .map_err(|e| format!("Invalid ID on line {}: '{}' ({e})", idx + 1, trimmed))?;
        *counts.entry(id).or_insert(0) += 1;
    }

    if counts.len() < 3 {
        return Err(format!(
            "Expected at least 3 distinct IDs, but found {}",
            counts.len()
        ));
    }

    // Sort by frequency ascending, then by ID ascending for determinism on ties
    let mut ranked: Vec<(i128, usize)> = counts.into_iter().collect();
    ranked.sort_by(|a, b| a.1.cmp(&b.1).then_with(|| a.0.cmp(&b.0)));

    let product: i128 = ranked.iter().take(3).map(|(id, _)| *id).product();
    Ok(product)
}

fn resolve_input_path() -> PathBuf {
    if let Some(arg_path) = env::args().nth(1) {
        return PathBuf::from(arg_path);
    }

    let default_path = PathBuf::from(r"C:\Computing\AOC\2026\DAY-01\input.txt");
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

    match bottom_three_product(&content) {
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
    fn example_from_prompt() {
        let sample = "\
57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76";
        assert_eq!(bottom_three_product(sample).unwrap(), 193050);
    }
}