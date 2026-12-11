use aoc_utils::*;

advent_of_code::solution!(11);

const ITEM: i64 = 2026;

type Range = (i64, i64);

// only include from r that which is within bounds
fn clip(r: Range, bounds: Range) -> Option<Range> {
    let lo = r.0.max(bounds.0);
    let hi = r.1.min(bounds.1);
    if lo <= hi { Some((lo, hi)) } else { None }
}

#[derive(Debug, Clone, Copy)]
enum Cond {
    Gt(i64),
    Lt(i64),
}

impl Cond {
    fn holds(&self, acc: i64) -> bool {
        match self {
            Cond::Gt(x) => acc > *x,
            Cond::Lt(x) => acc < *x,
        }
    }

    fn included(&self) -> Range {
        match self {
            Cond::Gt(x) => (x + 1, i64::MAX),
            Cond::Lt(x) => (i64::MIN, x - 1),
        }
    }

    fn excluded(&self) -> Range {
        match self {
            Cond::Gt(x) => (i64::MIN, *x),
            Cond::Lt(x) => (*x, i64::MAX),
        }
    }
}

#[derive(Debug, Clone, Copy)]
enum Inst {
    Add(i64),
    CondAdd(i64, Cond),
    Sub(i64),
    CondSub(i64, Cond),
}

impl From<&str> for Inst {
    fn from(value: &str) -> Self {
        let mut parts = value.split_whitespace();
        if value.contains(" acc + ") {
            let x = parts
                .nth(4)
                .unwrap()
                .parse::<i64>()
                .expect("Should find num in add");
            if value.contains(" if acc ") {
                let cond_s = parts.nth(2).unwrap();
                let y = parts
                    .next()
                    .unwrap()
                    .parse::<i64>()
                    .expect("Should find num in sub");
                match cond_s {
                    "<" => Self::CondAdd(x, Cond::Lt(y)),
                    ">" => Self::CondAdd(x, Cond::Gt(y)),
                    _ => panic!("Unexpected cond_s"),
                }
            } else {
                Self::Add(x)
            }
        } else {
            assert!(value.contains(" - acc"));
            let x = parts
                .nth(2)
                .unwrap()
                .parse::<i64>()
                .expect("Should find num in sub");
            if value.contains(" if acc ") {
                let cond_s = parts.nth(4).unwrap();
                let y = parts
                    .next()
                    .unwrap()
                    .parse::<i64>()
                    .expect("Should find cond val");
                match cond_s {
                    "<" => Self::CondSub(x, Cond::Lt(y)),
                    ">" => Self::CondSub(x, Cond::Gt(y)),
                    _ => panic!("Unexpected cond_s"),
                }
            } else {
                Self::Sub(x)
            }
        }
    }
}

impl Inst {
    fn run(&self, acc: i64) -> i64 {
        match self {
            Inst::Add(x) => acc + x,
            Inst::CondAdd(x, cond) => {
                if cond.holds(acc) {
                    acc + x
                } else {
                    acc
                }
            }
            Inst::Sub(x) => x - acc,
            Inst::CondSub(x, cond) => {
                if cond.holds(acc) {
                    x - acc
                } else {
                    acc
                }
            }
        }
    }

    fn reverse(&self, r: Range) -> (Option<Range>, Option<Range>) {
        match self {
            Inst::Add(x) => (Some((r.0 - x, r.1 - x)), None),
            Inst::CondAdd(x, cond) => {
                let add_x = (r.0 - x, r.1 - x);
                (clip(add_x, cond.included()), clip(r, cond.excluded()))
            }
            Inst::Sub(x) => (Some((x - r.1, x - r.0)), None),
            Inst::CondSub(x, cond) => {
                let sub_x = (x - r.1, x - r.0);
                (clip(sub_x, cond.included()), clip(r, cond.excluded()))
            }
        }
    }
}

pub fn part_one(input: &str) -> Option<i64> {
    let program = input.mlines(|s| Inst::from(s));
    Some(program.into_iter().fold(ITEM, |acc, i| i.run(acc)))
}

fn merge_ranges(mut rs: Vec<Range>) -> Vec<Range> {
    rs.sort_unstable();
    let mut merged = Vec::with_capacity(rs.len());
    let mut cursor = 0;
    while cursor < rs.len() {
        let mut r = rs[cursor];
        for r2 in rs.iter().skip(cursor + 1) {
            if r2.0 > r.1 + 1 {
                break;
            }
            cursor += 1;
            if r2.1 > r.1 {
                r.1 = r2.1;
            }
        }
        cursor += 1;
        merged.push(r);
    }
    merged
}

pub fn part_two(input: &str) -> Option<i64> {
    let final_ranges = input
        .lines()
        .map(Inst::from)
        .rev()
        .fold(vec![(ITEM, ITEM)], |acc, i| {
            let mut out = Vec::with_capacity(acc.len() * 2);
            for r in acc.into_iter() {
                let (r1, r2) = i.reverse(r);
                if let Some(r1) = r1 {
                    out.push(r1);
                }
                if let Some(r2) = r2 {
                    out.push(r2);
                }
            }
            // merge overlapping ranges
            merge_ranges(out)
        });
    Some(
        final_ranges
            .into_iter()
            .fold(0, |acc, r| acc + (r.1 - r.0 + 1)),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(3545));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(40));
    }
}
