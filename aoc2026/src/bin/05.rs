use aoc_utils::*;
use itertools::Itertools;

advent_of_code::solution!(5);

enum Opcode {
    App(usize),
    Mult(usize),
    Div(usize),
    Replace(usize, usize),
    Oct,
    Bksp,
}

impl From<&str> for Opcode {
    fn from(value: &str) -> Self {
        let mut chars = value.chars();
        let second_char = chars.nth(1).expect("Unexpected input");
        if value == "[bksp]" {
            Self::Bksp
        } else if value == "[oct]" {
            Self::Oct
        } else if second_char == '*' {
            Self::Mult(chars.next().unwrap().to_digit(10).unwrap() as usize)
        } else if second_char == '/' {
            Self::Div(chars.next().unwrap().to_digit(10).unwrap() as usize)
        } else if second_char.is_ascii_digit() {
            if chars.next().unwrap() == '-' {
                chars.next();
                Self::Replace(
                    second_char.to_digit(10).unwrap() as usize,
                    chars.next().unwrap().to_digit(10).unwrap() as usize,
                )
            } else {
                Self::App(second_char.to_digit(10).unwrap() as usize)
            }
        } else {
            panic!("Unexpected input")
        }
    }
}

impl Opcode {
    fn apply(&self, curr: usize) -> usize {
        match self {
            Opcode::App(x) => curr * 10 + x,
            Opcode::Mult(x) => curr * x,
            Opcode::Div(x) => curr / x,
            Opcode::Replace(x, y) => replace_digits(curr, *x, *y),
            Opcode::Oct => octal_as_decimal(curr),
            Opcode::Bksp => curr / 10,
        }
    }
}

pub fn part_one(input: &str) -> Option<u64> {
    let ops = input.split_whitespace().map(Opcode::from).collect_vec();
    let total = itertools::repeat_n(ops.iter(), 3)
        .multi_cartesian_product()
        .filter(|p| matches!(*p[0], Opcode::App(_) | Opcode::Replace(0, _)))
        .map(|p| {
            let res = p[0].apply(0);
            let res = p[1].apply(res);
            p[2].apply(res)
        })
        .unique()
        .sum::<usize>();
    Some(total as u64)
}

pub fn part_two(input: &str) -> Option<u64> {
    let ops = input.split_whitespace().map(Opcode::from).collect_vec();
    let mut seen = vec![false; 10_000];
    let mut results = Vec::new();
    let mut current_set = Vec::new();
    // build starting set
    ops.iter()
        .filter_map(|p| match p {
            Opcode::App(x) => Some(x),
            Opcode::Replace(0, x) => Some(x),
            _ => None,
        })
        .for_each(|&x| {
            if !seen[x] {
                seen[x] = true;
                results.push(x);
                current_set.push(x);
            }
        });
    // iterate until we see no new values
    while !current_set.is_empty() {
        let mut new = Vec::new();
        for x in current_set {
            for op in ops.iter() {
                let try_x = op.apply(x);
                if try_x < 10_000 && !seen[try_x] {
                    seen[try_x] = true;
                    results.push(try_x);
                    new.push(try_x);
                }
            }
        }
        current_set = new;
    }
    Some(results.iter().sum::<usize>() as u64)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(4268));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(35332647));
    }
}
