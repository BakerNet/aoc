use aoc_utils::*;
use itertools::Itertools;
use regex::Regex;
use tinyvec::array_vec;

advent_of_code::solution!(14);

fn parse_input(input: &str) -> Vec<(u64, u64, u64)> {
    let re = Regex::new(
        r"^(?:\w+) can fly (\d+) km/s for (\d+) seconds, but then must rest for (\d+) seconds.$",
    )
    .unwrap();

    input
        .lines()
        .map(|l| {
            let parts = re.captures(l).expect("Regex should parse the line");
            let speed = parts.get_num::<u64>(1);
            let speed_time_per_cycle = parts.get_num::<u64>(2);
            let rest_time_per_cycle = parts.get_num::<u64>(3);
            (speed, speed_time_per_cycle, rest_time_per_cycle)
        })
        .collect_vec()
}

pub fn part_one(input: &str) -> Option<u64> {
    let parsed = parse_input(input);
    #[cfg(test)]
    let duration = 1000;
    #[cfg(not(test))]
    let duration = 2503;
    parsed
        .into_iter()
        .map(|r| {
            let speed = r.0;
            let speed_time_per_cycle = r.1;
            let rest_time_per_cycle = r.2;
            let cycle_time = speed_time_per_cycle + rest_time_per_cycle;
            let cycle_distance = speed_time_per_cycle * speed;
            let num_cycles = duration / cycle_time;
            let remaining_speed_time = speed_time_per_cycle.min(duration % cycle_time);
            num_cycles * cycle_distance + remaining_speed_time * speed
        })
        .max()
}

pub fn part_two(input: &str) -> Option<u64> {
    let parsed = parse_input(input);
    #[cfg(test)]
    let duration = 1000;
    #[cfg(not(test))]
    let duration = 2503;
    // max 9 reindeer (only 2 in examples)
    let mut points = [0_u64; 9];
    for timestamp in 1..=duration {
        let mut curr_max = 0;
        let mut leading_reindeer = array_vec!([usize; 9]);
        parsed.iter().enumerate().for_each(|(i, r)| {
            let speed = r.0;
            let speed_time_per_cycle = r.1;
            let rest_time_per_cycle = r.2;
            let cycle_time = speed_time_per_cycle + rest_time_per_cycle;
            let cycle_distance = speed_time_per_cycle * speed;
            let num_cycles = timestamp / cycle_time;
            let remaining_speed_time = speed_time_per_cycle.min(timestamp % cycle_time);

            let total_dist = num_cycles * cycle_distance + remaining_speed_time * speed;
            if total_dist > curr_max {
                leading_reindeer.clear();
                curr_max = total_dist
            }
            if curr_max == total_dist {
                leading_reindeer.push(i);
            }
        });
        leading_reindeer.into_iter().for_each(|i| points[i] += 1);
    }
    points.into_iter().max()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(1120));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(689));
    }
}
