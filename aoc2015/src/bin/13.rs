use std::collections::HashMap;

use aoc_utils::*;
use itertools::Itertools;
use regex::Regex;

advent_of_code::solution!(13);

fn solve(input: &str, include_self: bool) -> u64 {
    let re = Regex::new(r"(\w+) would (gain|lose) (\d+) happiness units by sitting next to (\w+).")
        .unwrap();

    let mut name_mapper = UniqueStrIdMapper::new();
    let mut seating_values = HashMap::<UPair<usize>, i64>::new();

    input.lines().for_each(|l| {
        let parts = re.captures(l).expect("Regex should parse the line");
        let subject = parts.get(1).expect("Should find first name").as_str();
        let subject = name_mapper.id(subject);
        let object = parts.get(4).expect("Should find second name").as_str();
        let object = name_mapper.id(object);
        let gain_lose = if let Some(gain_lose) = parts.get(2) {
            let gain_lose = gain_lose.as_str();
            if gain_lose == "gain" {
                true
            } else if gain_lose == "lose" {
                false
            } else {
                panic!("Unexpected gain/lose");
            }
        } else {
            panic!("Should find gain/lose")
        };
        let magnitude = parts
            .get(3)
            .expect("Should find magnitude")
            .as_str()
            .parse::<i64>()
            .expect("Should be able to parse magnitude");
        let magnitude = if gain_lose { magnitude } else { -magnitude };
        let pair = UPair::<usize>::new(subject, object);
        seating_values
            .entry(pair)
            .and_modify(|x| *x += magnitude)
            .or_insert(magnitude);
    });
    let count = name_mapper.count();
    let range = 0..count;
    // permutations is not the most efficient solution here - but count is small
    // so it's fine.  For a better solution, using recursion with memoization or
    // finding all hamiltonian cycles and iterating those are alternative approaches
    // I'd consider
    let max = range
        .permutations(count)
        .map(|p| {
            let starting_value = if include_self {
                0
            } else {
                let first_last = UPair::new(p[0], p[p.len() - 1]);
                *seating_values
                    .get(&first_last)
                    .expect("Shoudl find first/last pair in seating values")
            };
            p.windows(2)
                .map(|w| UPair::new(w[0], w[1]))
                .fold(starting_value, |acc, pair| {
                    acc + seating_values
                        .get(&pair)
                        .expect("Should find pair in seating values")
                })
        })
        .max()
        .expect("Should find max value");
    max.try_into().expect("Max should be positive")
}

pub fn part_one(input: &str) -> Option<u64> {
    let max = solve(input, false);
    Some(max)
}

pub fn part_two(input: &str) -> Option<u64> {
    let max = solve(input, true);
    Some(max)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(330));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(286));
    }
}
