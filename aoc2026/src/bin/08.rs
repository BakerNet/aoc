advent_of_code::solution!(8);

fn parse_input(input: &str) -> (&str, usize, usize) {
    let mut lines = input.lines();
    let seed = lines
        .next()
        .expect("should have seed")
        .split_whitespace()
        .last()
        .unwrap();
    let start = lines
        .next()
        .expect("should have start")
        .split_whitespace()
        .last()
        .unwrap()
        .parse::<usize>()
        .expect("start should be numeric");
    let length = lines
        .next()
        .expect("should have length")
        .split_whitespace()
        .last()
        .unwrap()
        .parse::<usize>()
        .expect("length should be numeric");
    (seed, start, length)
}

fn simulate_until(seed: &str, target: usize) -> Vec<char> {
    let mut s = vec!['.'; target];
    seed.chars().enumerate().for_each(|(i, c)| s[i] = c);
    let mut end = seed.len();
    let mut cursor = 0;
    'outer: loop {
        let mut x = 0;
        while x < cursor + 1 {
            s[end] = s[cursor + cursor - x];
            end += 1;
            x += 1;
            if end == target {
                break 'outer;
            }
        }
        cursor += 1;
    }
    s
}

pub fn part_one(input: &str) -> Option<String> {
    let (seed, start, length) = parse_input(input);
    let s = simulate_until(seed, start + length);
    let password: String = s[start - 1..start + length - 1].iter().collect();
    Some(password)
}

// triangle numbers - n*(n+1)/2
// solve quadratic to get number of steps
fn steps_to_reach(target: usize) -> usize {
    let mut n = ((8 * target + 1).isqrt() - 1) / 2; // floor estimate
    if n * (n + 1) / 2 < target {
        n += 1; // round up if still short
    }
    n
}

pub fn part_two(input: &str) -> Option<String> {
    let (seed, start, length) = parse_input(input);
    let start = start + 100000000000000;
    let steps_needed = steps_to_reach(start + length);
    let length_at_needed_step = ((steps_needed - 1) * steps_needed / 2) + seed.len();
    let length_after_needed_step = (steps_needed * (steps_needed + 1) / 2) + seed.len();
    // hopefully this assert can simplify for us (it did)
    // I don't really want to do 2 fills
    assert!(start > length_at_needed_step && start + length < length_after_needed_step);
    let s = simulate_until(seed, steps_needed * 2);
    let s2: String = s[steps_needed - 1..steps_needed * 2 - 1]
        .iter()
        .rev()
        .skip(start - length_at_needed_step - 1)
        .take(length)
        .collect();
    Some(s2)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(String::from("dceacbed")));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(String::from("edebcaac")));
    }
}
