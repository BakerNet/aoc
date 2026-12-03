use aoc_utils::*;

advent_of_code::solution!(3);

fn find_squares(cmap: &[Vec<char>], x: usize, y: usize) -> u64 {
    let mut total = 0;
    let clamp = x.max(y);
    for side_len in 1..cmap[0].len() - clamp {
        if cmap[y + side_len][x] == '#'
            && cmap[y][x + side_len] == '#'
            && cmap[y + side_len][x + side_len] == '#'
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
    for y in 0..cmap.len() {
        for x in 0..cmap[0].len() {
            if cmap[y][x] == '#' {
                squares += find_squares(&cmap, x, y);
            }
        }
    }
    Some(squares)
}

fn find_squares_including_rotated(cmap: &[Vec<char>], x: usize, y: usize) -> u64 {
    let mut total = 0;
    for y2 in y..cmap.len() {
        for x2 in x + 1..cmap[0].len() {
            if cmap[y2][x2] == '#' {
                let x_offset = x2 - x;
                let y_offset = y2 - y;
                if x2 >= y_offset
                    && y2 + x_offset < cmap.len()
                    && cmap[y2 + x_offset][x2 - y_offset] == '#'
                    && x >= y_offset
                    && cmap[y + x_offset][x - y_offset] == '#'
                {
                    total += 1;
                }
            }
        }
    }
    total
}

pub fn part_two(input: &str) -> Option<u64> {
    let cmap = input.c_map();
    let mut squares = 0;
    assert_eq!(cmap.len(), cmap[0].len());
    for y in 0..cmap.len() {
        for x in 0..cmap[0].len() {
            if cmap[y][x] == '#' {
                squares += find_squares_including_rotated(&cmap, x, y);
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
