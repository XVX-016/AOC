use std::collections::HashMap;
use std::fs;

#[derive(Clone, Debug)]
enum Rule {
    Fixed(i64, i64),
    Offset { dx: i64, dy: i64, base: String },
    Midpoint { a: String, b: String },
}

fn main() {
    let input = fs::read_to_string("input.txt").expect("Failed to read input.txt");
    let (x, y) = solve(&input, "SHOVEL");
    println!("{},{}", x, y);
}

fn solve(input: &str, target: &str) -> (i64, i64) {
    let mut rules: HashMap<String, Rule> = HashMap::new();

    for line in input.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let tokens: Vec<&str> = line.split_whitespace().collect();
        let name = tokens[0].to_string();

        let rule = match tokens[2] {
            "at" => {
                let (x, y) = parse_coords(tokens[3]);
                Rule::Fixed(x, y)
            }
            "between" => Rule::Midpoint {
                a: tokens[3].to_string(),
                b: tokens[5].to_string(),
            },
            offset_str => {
                let (dx, dy) = parse_coords(offset_str);
                Rule::Offset {
                    dx,
                    dy,
                    base: tokens[4].to_string(),
                }
            }
        };

        rules.insert(name, rule);
    }

    let mut memo: HashMap<String, (i64, i64)> = HashMap::new();
    eval(target, &rules, &mut memo)
}

fn eval(
    name: &str,
    rules: &HashMap<String, Rule>,
    memo: &mut HashMap<String, (i64, i64)>,
) -> (i64, i64) {
    if let Some(&coords) = memo.get(name) {
        return coords;
    }

    let coords = match &rules[name] {
        Rule::Fixed(x, y) => (*x, *y),
        Rule::Offset { dx, dy, base } => {
            let (bx, by) = eval(base, rules, memo);
            (bx + dx, by + dy)
        }
        Rule::Midpoint { a, b } => {
            let (ax, ay) = eval(a, rules, memo);
            let (bx, by) = eval(b, rules, memo);
            ((ax + bx) / 2, (ay + by) / 2)
        }
    };

    memo.insert(name.to_string(), coords);
    coords
}

fn parse_coords(s: &str) -> (i64, i64) {
    let (x_str, y_str) = s.split_once(',').expect("Invalid coordinate pair");
    let x = x_str.parse::<i64>().expect("Invalid X coordinate");
    let y = y_str.parse::<i64>().expect("Invalid Y coordinate");
    (x, y)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_example() {
        let example = "\
A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B";
        assert_eq!(solve(example, "SHOVEL"), (10185, 13797));
    }
}