use std::collections::HashMap;

advent_of_code::solution!(16);

enum Constraint {
    Eq(u64),
    Gt(u64),
    Lt(u64),
}

impl Constraint {
    fn meets(&self, val: u64) -> bool {
        match self {
            Constraint::Eq(x) => val == *x,
            Constraint::Gt(x) => val > *x,
            Constraint::Lt(x) => val < *x,
        }
    }
}

fn solve(input: &str, constraints: &HashMap<&str, Constraint>) -> Option<u64> {
    let mut res = input.lines().filter_map(|l| {
        let mut parts = l.split_whitespace().peekable();
        let _ = parts.next();
        let sue_num = parts
            .next()
            .expect("Should find the Sue")
            .trim_end_matches(":")
            .parse::<u64>()
            .expect("Should be able to parse Sue num");
        while parts.peek().is_some() {
            let name = parts
                .next()
                .expect("Should have name")
                .trim_end_matches(":");
            let count = parts
                .next()
                .expect("Should have count")
                .trim_end_matches(",")
                .parse::<u64>()
                .expect("Should be able to parse count");
            let Some(cons) = constraints.get(name) else {
                panic!("Couldn't find this constraint");
            };
            if !cons.meets(count) {
                return None;
            }
        }
        Some(sue_num)
    });
    res.next()
}

pub fn part_one(input: &str) -> Option<u64> {
    let constraints = HashMap::from([
        ("children", Constraint::Eq(3)),
        ("cats", Constraint::Eq(7)),
        ("samoyeds", Constraint::Eq(2)),
        ("pomeranians", Constraint::Eq(3)),
        ("akitas", Constraint::Eq(0)),
        ("vizslas", Constraint::Eq(0)),
        ("goldfish", Constraint::Eq(5)),
        ("trees", Constraint::Eq(3)),
        ("cars", Constraint::Eq(2)),
        ("perfumes", Constraint::Eq(1)),
    ]);
    solve(input, &constraints)
}

pub fn part_two(input: &str) -> Option<u64> {
    let constraints = HashMap::from([
        ("children", Constraint::Eq(3)),
        ("cats", Constraint::Gt(7)),
        ("samoyeds", Constraint::Eq(2)),
        ("pomeranians", Constraint::Lt(3)),
        ("akitas", Constraint::Eq(0)),
        ("vizslas", Constraint::Eq(0)),
        ("goldfish", Constraint::Lt(5)),
        ("trees", Constraint::Gt(3)),
        ("cars", Constraint::Eq(2)),
        ("perfumes", Constraint::Eq(1)),
    ]);
    solve(input, &constraints)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        // there is no Example data - so None found
        assert_eq!(result, None);
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        // there is no Example data - so None found
        assert_eq!(result, None);
    }
}
