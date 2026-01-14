advent_of_code::solution!(20);

pub fn sum_of_presents(n: u64) -> u64 {
    let mut total = 0;
    //
    let square = n.isqrt() + 1;
    for x in 1..square {
        if n.is_multiple_of(x) {
            total += x;
            total += n / x;
        }
    }
    total * 10
}

pub fn part_one(input: &str) -> Option<u64> {
    let target = input.trim().parse::<u64>().expect("Should find number");
    // reaslistically, the min will never be less than 2 orders of magnitude below the target
    (target / 100..target / 10).find(|i| sum_of_presents(*i) >= target)
}

pub fn sum_of_presents_2(n: u64) -> u64 {
    let mut total = 0;
    let square = n.isqrt() + 1;
    for x in 1..square {
        if n.is_multiple_of(x) {
            if x <= 50 {
                // the upper divisor can't possibly have visited 50 houses yet
                total += n / x
            }
            if n / x <= 50 {
                // the lower divisor hasn't visited 50 houses yet
                total += x;
            }
        }
    }
    total * 11
}

pub fn part_two(input: &str) -> Option<u64> {
    let target = input.trim().parse::<u64>().expect("Should find number");
    (target / 100..target / 10).find(|i| sum_of_presents_2(*i) >= target)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(48));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(36));
    }
}
