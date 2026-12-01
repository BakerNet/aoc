use std::collections::HashMap;

use aoc_utils::*;
use itertools::{Either, Itertools};

advent_of_code::solution!(1);

fn solve(input: &str, top: bool) -> u64 {
    let ids = input.mlines(|s| ufroms(s));
    let sorted = ids
        .iter()
        .fold(HashMap::<u64, u64>::new(), |mut acc, i| {
            *acc.entry(*i).or_default() += 1;
            acc
        })
        .into_iter()
        .sorted_by_key(|x| x.1);
    let sorted = if top {
        Either::Left(sorted.rev())
    } else {
        Either::Right(sorted)
    };
    sorted.map(|x| x.0).take(3).product()
}

pub fn part_one(input: &str) -> Option<u64> {
    Some(solve(input, true))
}

pub fn part_two(input: &str) -> Option<u64> {
    Some(solve(input, false))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(186276));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(193050));
    }
}
