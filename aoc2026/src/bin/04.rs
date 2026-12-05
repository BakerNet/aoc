use itertools::Itertools;

advent_of_code::solution!(4);

#[derive(Clone, Copy, Debug)]
enum Color {
    R,
    O,
    Y,
    G,
    B,
    V,
    Unknown,
}

impl From<char> for Color {
    fn from(value: char) -> Self {
        match value {
            'r' => Color::R,
            'o' => Color::O,
            'y' => Color::Y,
            'g' => Color::G,
            'b' => Color::B,
            'v' => Color::V,
            '?' => Color::Unknown,
            default => panic!("Unexpected color char {default}"),
        }
    }
}

impl PartialEq for Color {
    fn eq(&self, other: &Self) -> bool {
        matches!(self, Color::Unknown)
            || matches!(other, Color::Unknown)
            || core::mem::discriminant(self) == core::mem::discriminant(other)
    }
}

impl Eq for Color {}

fn find_ops(cv: &[Color]) -> usize {
    let mut ops = 0;
    for i in 1..=cv.len() {
        ops = i;
        let cv_iter = cv.iter().chunks(i);
        let mut cv_iter = cv_iter.into_iter();
        let mut substr = cv_iter.next().unwrap().collect_vec();
        if !cv_iter.any(|ss| {
            ss.into_iter().enumerate().any(|(i2, c)| {
                // lock in unknowns during iteration
                if matches!(substr[i2], Color::Unknown) && !matches!(c, Color::Unknown) {
                    substr[i2] = c;
                }
                c != substr[i2]
            })
        }) {
            break;
        }
    }
    ops
}

pub fn part_one(input: &str) -> Option<u64> {
    let ops_per_line = input
        .lines()
        .map(|l| find_ops(&l.chars().map(Color::from).collect_vec()));
    Some(ops_per_line.sum::<usize>() as u64)
}

pub fn part_two(input: &str) -> Option<u64> {
    let cv = input
        .lines()
        .flat_map(|l| l.chars().map(Color::from))
        .collect_vec();
    Some(find_ops(&cv) as u64)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(31));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(16));
    }
}
