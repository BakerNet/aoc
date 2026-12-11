use aoc_utils::*;

advent_of_code::solution!(18);

pub fn solve(input: &str, corners_on: bool) -> u64 {
    let map = input.c_map();
    let bounds = Bounds(map.len() - 1, map[0].len() - 1);
    let points = map.pointsv();
    #[cfg(test)]
    let iters = 5;
    #[cfg(not(test))]
    let iters = 100;
    let mut curr = map;
    if corners_on {
        curr[0][0] = '#';
        curr[0][bounds.1] = '#';
        curr[bounds.0][0] = '#';
        curr[bounds.0][bounds.1] = '#';
    }
    for _ in 0..iters {
        let prev = curr.clone();
        points.iter().for_each(|p| {
            let neighbors = DirExt::neighbors(*p, bounds);
            let on_neighbors = neighbors
                .iter()
                .filter(|p2| prev[p2.0][p2.1] == '#')
                .count();
            let new = match (prev[p.0][p.1], on_neighbors) {
                ('#', 2 | 3) => '#',
                ('#', _) => '.',
                ('.', 3) => '#',
                _ => '.',
            };
            curr[p.0][p.1] = new;
        });
        if corners_on {
            curr[0][0] = '#';
            curr[0][bounds.1] = '#';
            curr[bounds.0][0] = '#';
            curr[bounds.0][bounds.1] = '#';
        }
    }
    curr.into_iter().flatten().filter(|c| *c == '#').count() as u64
}

pub fn part_one(input: &str) -> Option<u64> {
    Some(solve(input, false))
}

pub fn part_two(input: &str) -> Option<u64> {
    Some(solve(input, true))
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
        assert_eq!(result, Some(17));
    }
}
