use aoc_utils::*;

advent_of_code::solution!(3);

fn find_squares(cmap: &[Vec<char>], row: usize, col: usize) -> u64 {
    let mut total = 0;
    let clamp = row.max(col);
    for side_len in 1..cmap[0].len() - clamp {
        if cmap[row + side_len][col] == '#'
            && cmap[row][col + side_len] == '#'
            && cmap[row + side_len][col + side_len] == '#'
        {
            total += 1;
        }
    }
    total
}

pub fn part_one(input: &str) -> Option<u64> {
    let cmap = input.c_map();
    let mut squares = 0;
    assert_eq!(cmap.len(), cmap[0].len());
    for row in 0..cmap.len() {
        for col in 0..cmap[0].len() {
            if cmap[row][col] == '#' {
                squares += find_squares(&cmap, row, col);
            }
        }
    }
    Some(squares)
}

fn find_squares_including_rotated(cmap: &[Vec<char>], row: usize, col: usize) -> u64 {
    let bounds = Bounds(cmap.len(), cmap[0].len());
    let mut total = 0;
    for dy in 0..=col.min(bounds.0 - 1 - row) {
        let max_dx = (bounds.1 - 1 - col).min(bounds.0 - 1 - row - dy);
        for dx in 1..=max_dx {
            if cmap[row + dy][col + dx] == '#'
                && cmap[row + dy + dx][col + dx - dy] == '#'
                && cmap[row + dx][col - dy] == '#'
            {
                total += 1;
            }
        }
    }
    total
}

pub fn part_two(input: &str) -> Option<u64> {
    let cmap = input.c_map();
    let mut squares = 0;
    assert_eq!(cmap.len(), cmap[0].len());
    for row in 0..cmap.len() {
        for col in 0..cmap[0].len() {
            if cmap[row][col] == '#' {
                squares += find_squares_including_rotated(&cmap, row, col);
            }
        }
    }
    Some(squares)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(30));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(50));
    }
}
