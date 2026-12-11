use std::fs;

enum Op {
    Add(i128),
    SubFrom(i128),
}

enum Cond {
    Lt(i128),
    Gt(i128),
}

struct Inst {
    op: Op,
    cond: Option<Cond>,
}

fn parse_inst(line: &str) -> Inst {
    let s = line.trim();
    let (code_part, cond_part) = match s.split_once(" if ") {
        Some((a, b)) => (a.trim(), Some(b.trim())),
        None => (s, None),
    };

    let rhs = code_part
        .strip_prefix("acc =")
        .unwrap_or(code_part)
        .trim();

    let op = if let Some(rest) = rhs.strip_prefix("acc +") {
        let val: i128 = rest.trim().parse().unwrap();
        Op::Add(val)
    } else if let Some((a, rest)) = rhs.split_once("- acc") {
        if rest.trim().is_empty() {
            let val: i128 = a.trim().parse().unwrap();
            Op::SubFrom(val)
        } else {
            panic!("Unknown instruction: {}", line);
        }
    } else {
        panic!("Unknown instruction: {}", line);
    };

    let cond = cond_part.map(|c| {
        if let Some(rest) = c.strip_prefix("acc <") {
            Cond::Lt(rest.trim().parse().unwrap())
        } else if let Some(rest) = c.strip_prefix("acc >") {
            Cond::Gt(rest.trim().parse().unwrap())
        } else {
            panic!("Unknown condition: {}", c);
        }
    });

    Inst { op, cond }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct Interval {
    lo: i128,
    hi: i128,
}

impl Interval {
    fn new(lo: i128, hi: i128) -> Option<Self> {
        if lo <= hi {
            Some(Self { lo, hi })
        } else {
            None
        }
    }

    fn len(self) -> i128 {
        self.hi - self.lo + 1
    }

    fn intersect(self, other: Self) -> Option<Self> {
        Self::new(self.lo.max(other.lo), self.hi.min(other.hi))
    }

    fn invert_op(self, op: &Op) -> Self {
        match *op {
            Op::Add(x) => Self {
                lo: self.lo - x,
                hi: self.hi - x,
            },
            Op::SubFrom(x) => Self {
                lo: x - self.hi,
                hi: x - self.lo,
            },
        }
    }
}

fn merge_intervals(mut intervals: Vec<Interval>) -> Vec<Interval> {
    if intervals.is_empty() {
        return intervals;
    }
    intervals.sort_unstable();
    let mut merged = Vec::with_capacity(intervals.len());
    let mut cur = intervals[0];
    for iv in intervals.into_iter().skip(1) {
        if iv.lo <= cur.hi + 1 {
            cur.hi = cur.hi.max(iv.hi);
        } else {
            merged.push(cur);
            cur = iv;
        }
    }
    merged.push(cur);
    merged
}

fn solve_part1(instructions: &[Inst]) -> i128 {
    let mut acc: i128 = 2026;
    for inst in instructions {
        let should_run = match inst.cond {
            None => true,
            Some(Cond::Lt(y)) => acc < y,
            Some(Cond::Gt(y)) => acc > y,
        };
        if should_run {
            acc = match inst.op {
                Op::Add(x) => acc + x,
                Op::SubFrom(x) => x - acc,
            };
        }
    }
    acc
}

fn solve_part2(instructions: &[Inst]) -> i128 {
    let inf: i128 = 1_000_000_000_000_000_000_000_000;
    let mut intervals = vec![Interval { lo: 2026, hi: 2026 }];

    for inst in instructions.iter().rev() {
        let mut prev_intervals = Vec::new();

        for &iv in &intervals {
            match inst.cond {
                None => {
                    prev_intervals.push(iv.invert_op(&inst.op));
                }
                Some(Cond::Lt(y)) => {
                    let true_dom = Interval { lo: -inf, hi: y - 1 };
                    let false_dom = Interval { lo: y, hi: inf };

                    if let Some(pre) = iv.invert_op(&inst.op).intersect(true_dom) {
                        prev_intervals.push(pre);
                    }
                    if let Some(pre) = iv.intersect(false_dom) {
                        prev_intervals.push(pre);
                    }
                }
                Some(Cond::Gt(y)) => {
                    let true_dom = Interval { lo: y + 1, hi: inf };
                    let false_dom = Interval { lo: -inf, hi: y };

                    if let Some(pre) = iv.invert_op(&inst.op).intersect(true_dom) {
                        prev_intervals.push(pre);
                    }
                    if let Some(pre) = iv.intersect(false_dom) {
                        prev_intervals.push(pre);
                    }
                }
            }
        }

        intervals = merge_intervals(prev_intervals);
    }

    intervals.into_iter().map(Interval::len).sum()
}

fn main() {
    let paths = [
        r"C:\Computing\AOC\2026\DAY-11\input.txt",
        "input.txt",
    ];
    let mut content = None;
    for p in &paths {
        if let Ok(s) = fs::read_to_string(p) {
            content = Some(s);
            break;
        }
    }
    let input = content.unwrap_or_default();

    let instructions: Vec<Inst> = input
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(parse_inst)
        .collect();

    println!("Part 1: {}", solve_part1(&instructions));
    println!("Part 2: {}", solve_part2(&instructions));
}