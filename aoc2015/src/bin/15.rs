use aoc_utils::*;
use itertools::Itertools;
use regex::Regex;

advent_of_code::solution!(15);

fn parse_input(input: &str) -> Vec<(i64, i64, i64, i64, u64)> {
    let re = Regex::new(r"^(?:\w+): capacity (-?\d+), durability (-?\d+), flavor (-?\d+), texture (-?\d+), calories (-?\d+)$").unwrap();

    input
        .lines()
        .map(|l| {
            let parts = re.captures(l).expect("Regex should work");
            (
                parts.get_num(1),
                parts.get_num(2),
                parts.get_num(3),
                parts.get_num(4),
                parts.get_num(5),
            )
        })
        .collect_vec()
}

fn compute_score(ingredients: &[(i64, i64, i64, i64, u64)], amounts: &[i64]) -> u64 {
    let (capacity, durability, flavor, texture) =
        ingredients
            .iter()
            .zip(amounts)
            .fold((0, 0, 0, 0), |acc, (ing, a)| {
                (
                    acc.0 + ing.0 * a,
                    acc.1 + ing.1 * a,
                    acc.2 + ing.2 * a,
                    acc.3 + ing.3 * a,
                )
            });

    0.max(capacity) as u64 * 0.max(durability) as u64 * 0.max(flavor) as u64 * 0.max(texture) as u64
}

fn compute_calories(ingredients: &[(i64, i64, i64, i64, u64)], amounts: &[i64]) -> u64 {
    ingredients
        .iter()
        .zip(amounts)
        .map(|(ing, &a)| ing.4 * a as u64)
        .sum()
}

fn solve(ingredients: &[(i64, i64, i64, i64, u64)], calorie_constraint: Option<u64>) -> u64 {
    let mut best_score = 0;

    #[cfg(test)]
    for a in 0..=100 {
        let b = 100 - a;
        let amounts = vec![a, b];
        if let Some(target) = calorie_constraint {
            if compute_calories(ingredients, &amounts) != target {
                continue;
            }
        }
        let score = compute_score(ingredients, &amounts);
        best_score = best_score.max(score);
    }
    #[cfg(not(test))]
    for a in 0..=100 {
        for b in 0..=(100 - a) {
            for c in 0..=(100 - a - b) {
                let d = 100 - a - b - c;
                let amounts = vec![a, b, c, d];
                if let Some(target) = calorie_constraint {
                    if compute_calories(ingredients, &amounts) != target {
                        continue;
                    }
                }
                let score = compute_score(ingredients, &amounts);
                best_score = best_score.max(score);
            }
        }
    }

    best_score
}

pub fn part_one(input: &str) -> Option<u64> {
    let ingredients = parse_input(input);
    Some(solve(&ingredients, None))
}

pub fn part_two(input: &str) -> Option<u64> {
    let ingredients = parse_input(input);
    Some(solve(&ingredients, Some(500)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(62842880));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(57600000));
    }
}
