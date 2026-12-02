use aoc_utils::*;
use itertools::Itertools;

advent_of_code::solution!(2);

// repeating roygbv
#[derive(Clone, Copy, Debug)]
enum Color {
    R,
    O,
    Y,
    G,
    B,
    V,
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
            default => panic!("Unexpected color char {default}"),
        }
    }
}

impl Color {
    fn val(&self) -> u64 {
        match self {
            Self::R => 1,
            Self::O => 2,
            Self::Y => 3,
            Self::G => 4,
            Self::B => 5,
            Self::V => 6,
        }
    }

    fn next(&self, other: &Self) -> u64 {
        if other.val() == self.val() {
            return 6;
        }
        if other.val() > self.val() {
            return other.val() - self.val();
        }
        6 - self.val() + other.val()
    }
}

pub fn part_one(input: &str) -> Option<u64> {
    let res = input
        .trim()
        .chars()
        .map(Color::from)
        .fold((Color::R, 0), |(curr, acc), next| {
            let acc = acc + curr.next(&next);
            (next, acc)
        });
    Some(res.1)
}

pub fn part_two(input: &str) -> Option<u64> {
    let counts = input
        .trim()
        .chars()
        .map(Color::from)
        .fold(vec![0_i64; 6], |mut acc, c| {
            acc[c.val() as usize - 1] += 1;
            acc
        });
    let mut total = 0;
    for i in 1..7 {
        // not r
        if i != 6 {
            total -= 1;
        }
        let i = 6 - i;
        total += counts[i] * 6;
    }
    Some(total as u64)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(16));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(25));
    }
}
