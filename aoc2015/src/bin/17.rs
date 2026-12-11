use aoc_utils::*;
use itertools::Itertools;

advent_of_code::solution!(17);

fn recurse(nums: &[u64], count: u64, curr: u64, target: u64) -> u64 {
    if curr > target || nums.is_empty() {
        return count;
    }
    let mut count = count;
    for (i, n) in nums.iter().enumerate() {
        let new_curr = curr + *n;
        if new_curr > target {
            continue;
        }
        if new_curr == target {
            count += 1;
            continue;
        }
        let rest = &nums[i + 1..];
        count += recurse(rest, 0, new_curr, target);
    }
    count
}

pub fn part_one(input: &str) -> Option<u64> {
    let nums = input.mlinesv(|l| l.parse::<u64>().expect("Should parse"));
    #[cfg(test)]
    let target = 25;
    #[cfg(not(test))]
    let target = 150;
    Some(recurse(&nums, 0, 0, target))
}

pub fn part_two(input: &str) -> Option<u64> {
    let nums = input.mlinesv(|l| l.parse::<u64>().expect("Should parse"));
    #[cfg(test)]
    let target = 25;
    #[cfg(not(test))]
    let target = 150;
    let mut count = 0;
    for n in 2..nums.len() {
        for c in nums.iter().combinations(n) {
            if c.iter().copied().sum::<u64>() == target {
                count += 1;
            }
        }
        if count > 0 {
            break;
        }
    }
    Some(count)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(4));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(3));
    }
}
