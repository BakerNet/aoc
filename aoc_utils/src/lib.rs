use std::{
    cmp::Ordering,
    collections::HashMap,
    fmt::Debug,
    hash::{Hash, Hasher},
    ops::{Add, Index, IndexMut},
    str::FromStr,
};

use itertools::Itertools;
use regex::{Captures, Regex};
use tinyvec::{ArrayVec, array_vec};

/// 2D grid point: `Point(row, col)`
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, PartialOrd, Hash, Ord)]
pub struct Point(pub usize, pub usize);

/// Index a grid directly by `Point`: `map[point]`
impl<T> Index<Point> for Vec<Vec<T>> {
    type Output = T;

    fn index(&self, p: Point) -> &T {
        &self[p.0][p.1]
    }
}

impl<T> IndexMut<Point> for Vec<Vec<T>> {
    fn index_mut(&mut self, p: Point) -> &mut T {
        &mut self[p.0][p.1]
    }
}

/// Same as above for slices, so functions can take `&[Vec<T>]` (clippy::ptr_arg).
/// The `Vec<Vec<T>>` impls are still needed: on an owned `Vec`, `Vec`'s own
/// `Index<I: SliceIndex>` is picked first and rejects `Point`.
impl<T> Index<Point> for [Vec<T>] {
    type Output = T;

    fn index(&self, p: Point) -> &T {
        &self[p.0][p.1]
    }
}

impl<T> IndexMut<Point> for [Vec<T>] {
    fn index_mut(&mut self, p: Point) -> &mut T {
        &mut self[p.0][p.1]
    }
}

/// Find first occurrence of value in 2D grid
pub fn find_point<U>(map: &[Vec<U>], val: U) -> Point
where
    U: PartialEq,
{
    map.iter()
        .enumerate()
        .find_map(|(row, v)| {
            v.iter().enumerate().find_map(|(col, item)| {
                if *item == val {
                    Some(Point(row, col))
                } else {
                    None
                }
            })
        })
        .expect("Should find point")
}

/// Grid boundaries: `Bounds(max_row, max_col)`
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Bounds(pub usize, pub usize);

/// 2D grid point with signed coords: `IPoint(row, col)`
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, PartialOrd, Hash)]
pub struct IPoint(pub i64, pub i64);

impl Add for IPoint {
    type Output = Self;

    fn add(self, rhs: Self) -> Self::Output {
        Self(self.0 + rhs.0, self.1 + rhs.1)
    }
}

/// 4-directional navigation
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Dir {
    Up,
    Down,
    Left,
    Right,
}

/// Manhattan distance between two points
pub fn dist(p: Point, p2: Point) -> usize {
    let x = p.0.abs_diff(p2.0);
    let y = p.1.abs_diff(p2.1);
    x + y
}

impl Dir {
    /// Get all 4-directional neighbors within bounds
    pub fn neighbors(p: Point, b: Bounds) -> ArrayVec<[Point; 4]> {
        let mut ns = array_vec!([Point; 4]);

        if p.0 > 0 {
            ns.push(Point(p.0 - 1, p.1));
        }
        if p.0 < b.0 {
            ns.push(Point(p.0 + 1, p.1));
        }
        if p.1 > 0 {
            ns.push(Point(p.0, p.1 - 1));
        }
        if p.1 < b.1 {
            ns.push(Point(p.0, p.1 + 1));
        }
        ns
    }

    /// Get all 4-directional neighbors (unbounded, signed)
    pub fn ineighbors(p: IPoint) -> ArrayVec<[IPoint; 4]> {
        let mut ns = array_vec!([IPoint; 4]);

        ns.push(IPoint(p.0 - 1, p.1));
        ns.push(IPoint(p.0 + 1, p.1));
        ns.push(IPoint(p.0, p.1 - 1));
        ns.push(IPoint(p.0, p.1 + 1));
        ns
    }

    /// Rotate clockwise
    pub fn cw(self) -> Dir {
        match self {
            Dir::Up => Dir::Right,
            Dir::Down => Dir::Left,
            Dir::Left => Dir::Up,
            Dir::Right => Dir::Down,
        }
    }

    /// Rotate counter-clockwise
    pub fn ccw(self) -> Dir {
        match self {
            Dir::Up => Dir::Left,
            Dir::Down => Dir::Right,
            Dir::Left => Dir::Down,
            Dir::Right => Dir::Up,
        }
    }

    /// Reverse direction (180° turn)
    pub fn rev(self) -> Dir {
        match self {
            Dir::Up => Dir::Down,
            Dir::Down => Dir::Up,
            Dir::Left => Dir::Right,
            Dir::Right => Dir::Left,
        }
    }

    /// Move one step in this direction (bounded, returns None if out of bounds)
    pub fn next(&self, p: Point, b: Bounds) -> Option<Point> {
        match self {
            Dir::Up => {
                if p.0 > 0 {
                    Some(Point(p.0 - 1, p.1))
                } else {
                    None
                }
            }
            Dir::Down => {
                if p.0 < b.0 {
                    Some(Point(p.0 + 1, p.1))
                } else {
                    None
                }
            }
            Dir::Left => {
                if p.1 > 0 {
                    Some(Point(p.0, p.1 - 1))
                } else {
                    None
                }
            }
            Dir::Right => {
                if p.1 < b.1 {
                    Some(Point(p.0, p.1 + 1))
                } else {
                    None
                }
            }
        }
    }

    /// Move one step in this direction (unbounded, may underflow)
    pub fn inext(&self, p: IPoint) -> IPoint {
        match self {
            Dir::Up => IPoint(p.0 - 1, p.1),
            Dir::Down => IPoint(p.0 + 1, p.1),
            Dir::Left => IPoint(p.0, p.1 - 1),
            Dir::Right => IPoint(p.0, p.1 + 1),
        }
    }
}

/// 8-directional navigation (includes diagonals)
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DirExt {
    Up,
    UpLeft,
    UpRight,
    Down,
    DownLeft,
    DownRight,
    Left,
    Right,
}

impl DirExt {
    /// Get all 8-directional neighbors within bounds
    pub fn neighbors(p: Point, b: Bounds) -> ArrayVec<[Point; 8]> {
        let mut ns = array_vec!([Point; 8]);

        if p.0 > 0 {
            ns.push(Point(p.0 - 1, p.1));

            if p.1 > 0 {
                ns.push(Point(p.0 - 1, p.1 - 1));
            }
            if p.1 < b.1 {
                ns.push(Point(p.0 - 1, p.1 + 1));
            }
        }
        if p.0 < b.0 {
            ns.push(Point(p.0 + 1, p.1));

            if p.1 > 0 {
                ns.push(Point(p.0 + 1, p.1 - 1));
            }
            if p.1 < b.1 {
                ns.push(Point(p.0 + 1, p.1 + 1));
            }
        }
        if p.1 > 0 {
            ns.push(Point(p.0, p.1 - 1));
        }
        if p.1 < b.1 {
            ns.push(Point(p.0, p.1 + 1));
        }
        ns
    }

    /// Get all 8-directional neighbors (unbounded, signed)
    pub fn ineighbors(p: IPoint) -> ArrayVec<[IPoint; 8]> {
        let mut ns = array_vec!([IPoint; 8]);

        ns.push(IPoint(p.0 - 1, p.1));
        ns.push(IPoint(p.0 - 1, p.1 - 1));
        ns.push(IPoint(p.0 - 1, p.1 + 1));
        ns.push(IPoint(p.0 + 1, p.1));
        ns.push(IPoint(p.0 + 1, p.1 - 1));
        ns.push(IPoint(p.0 + 1, p.1 + 1));
        ns.push(IPoint(p.0, p.1 - 1));
        ns.push(IPoint(p.0, p.1 + 1));
        ns
    }

    /// Move one step in this direction (bounded, returns None if out of bounds)
    pub fn next(&self, p: Point, b: Bounds) -> Option<Point> {
        match self {
            DirExt::Up => {
                if p.0 > 0 {
                    Some(Point(p.0 - 1, p.1))
                } else {
                    None
                }
            }
            DirExt::UpLeft => {
                if p.0 > 0 && p.1 > 0 {
                    Some(Point(p.0 - 1, p.1 - 1))
                } else {
                    None
                }
            }
            DirExt::UpRight => {
                if p.0 > 0 && p.1 < b.1 {
                    Some(Point(p.0 - 1, p.1 + 1))
                } else {
                    None
                }
            }
            DirExt::Down => {
                if p.0 < b.0 {
                    Some(Point(p.0 + 1, p.1))
                } else {
                    None
                }
            }
            DirExt::DownLeft => {
                if p.0 < b.0 && p.1 > 0 {
                    Some(Point(p.0 + 1, p.1 - 1))
                } else {
                    None
                }
            }
            DirExt::DownRight => {
                if p.0 < b.0 && p.1 < b.1 {
                    Some(Point(p.0 + 1, p.1 + 1))
                } else {
                    None
                }
            }
            DirExt::Left => {
                if p.1 > 0 {
                    Some(Point(p.0, p.1 - 1))
                } else {
                    None
                }
            }
            DirExt::Right => {
                if p.1 < b.1 {
                    Some(Point(p.0, p.1 + 1))
                } else {
                    None
                }
            }
        }
    }

    /// Move one step in this direction (unbounded, may underflow)
    pub fn inext(&self, p: IPoint) -> IPoint {
        match self {
            DirExt::Up => IPoint(p.0 - 1, p.1),
            DirExt::UpLeft => IPoint(p.0 - 1, p.1 - 1),
            DirExt::UpRight => IPoint(p.0 - 1, p.1 + 1),
            DirExt::Down => IPoint(p.0 + 1, p.1),
            DirExt::DownLeft => IPoint(p.0 + 1, p.1 - 1),
            DirExt::DownRight => IPoint(p.0 + 1, p.1 + 1),
            DirExt::Left => IPoint(p.0, p.1 - 1),
            DirExt::Right => IPoint(p.0, p.1 + 1),
        }
    }
}

/// Add signed int to usize (handles negative)
pub fn iadd<I>(x: usize, y: I) -> usize
where
    I: Into<i64>,
{
    let y = y.into();
    if y < 0 {
        x - (-y) as usize
    } else {
        x + y as usize
    }
}

/// Add signed int to u64 (handles negative)
pub fn iadd64<I>(x: u64, y: I) -> u64
where
    I: Into<i64>,
{
    let y = y.into();
    if y < 0 { x - (-y) as u64 } else { x + y as u64 }
}

/// Parse str to u64
pub fn ufroms(s: &str) -> u64 {
    s.parse().expect("Should parse number")
}

/// Parse char digit to u32
pub fn ufromc(c: char) -> u32 {
    c.to_digit(10).expect("Should parse number")
}

/// Input parsing convenience methods
pub trait InputParse<'a> {
    /// Map function over each line
    fn mlines<F, U>(self, f: F) -> Vec<U>
    where
        F: FnMut(&str) -> U;

    /// Apply regex to each line and map captures
    fn regex_mlines<F, U>(self, re: Regex, f: F) -> Vec<U>
    where
        F: FnMut(Captures) -> U + Copy;

    /// Parse to char grid `Vec<Vec<char>>`
    fn c_map(self) -> Vec<Vec<char>>;

    /// Parse to char grid with mapping function
    fn c_mmap<F, U>(self, f: F) -> Vec<Vec<U>>
    where
        F: FnMut(char) -> U + Copy;

    /// Split lines by whitespace to `Vec<Vec<&str>>`
    fn ws_map(self) -> Vec<Vec<&'a str>>;

    /// Split lines by whitespace and map each token
    fn ws_mmap<F, U>(self, f: F) -> Vec<Vec<U>>
    where
        F: FnMut(&str) -> U + Copy;

    /// Split input by double newlines
    fn blocks(self) -> Vec<&'a str>;

    /// Split by double newlines and map each block
    fn mblocks<F, U>(self, f: F) -> Vec<U>
    where
        F: FnMut(&str) -> U;
}

impl<'a> InputParse<'a> for &'a str {
    fn mlines<F, U>(self, f: F) -> Vec<U>
    where
        F: FnMut(&str) -> U,
    {
        self.lines().map(f).collect_vec()
    }

    fn regex_mlines<F, U>(self, re: Regex, f: F) -> Vec<U>
    where
        F: FnMut(Captures) -> U + Copy,
    {
        self.lines()
            .map(|l| re.captures(l).map(f).expect("Regex should work"))
            .collect_vec()
    }

    fn c_map(self) -> Vec<Vec<char>> {
        self.lines().map(|l| l.chars().collect_vec()).collect_vec()
    }

    fn c_mmap<F, U>(self, f: F) -> Vec<Vec<U>>
    where
        F: FnMut(char) -> U + Copy,
    {
        self.lines()
            .map(|l| l.chars().map(f).collect_vec())
            .collect_vec()
    }

    fn ws_map(self) -> Vec<Vec<&'a str>> {
        self.lines()
            .map(|l| l.split_whitespace().collect_vec())
            .collect_vec()
    }

    fn ws_mmap<F, U>(self, f: F) -> Vec<Vec<U>>
    where
        F: FnMut(&str) -> U + Copy,
    {
        self.lines()
            .map(|l| l.split_whitespace().map(f).collect_vec())
            .collect_vec()
    }

    fn blocks(self) -> Vec<&'a str> {
        self.split("\n\n").collect_vec()
    }

    fn mblocks<F, U>(self, f: F) -> Vec<U>
    where
        F: FnMut(&str) -> U,
    {
        self.split("\n\n").map(f).collect_vec()
    }
}

pub fn print_c_map(map: &[Vec<char>]) {
    println!("Map:");
    map.iter().for_each(|v| {
        for c in v.iter() {
            print!("{}", c);
        }
        println!();
    });
}

// Convenience methods for working with maps
pub trait MapUtils {
    // Get list of all points in the map
    fn points(&self) -> Vec<Point>;

    // Iterate over all points in the map without allocating
    fn points_iter(&self) -> impl Iterator<Item = Point>;
}

impl<T> MapUtils for Vec<Vec<T>> {
    fn points(&self) -> Vec<Point> {
        self.points_iter().collect_vec()
    }

    fn points_iter(&self) -> impl Iterator<Item = Point> {
        self.iter()
            .enumerate()
            .flat_map(|(x, v)| (0..v.len()).map(move |y| Point(x, y)))
    }
}

/// Extract numbers from regex captures
pub trait ExtractNum {
    /// Parse capture group at position to number type
    fn get_num<U>(&self, pos: usize) -> U
    where
        U: FromStr,
        <U as FromStr>::Err: Debug;
}

impl ExtractNum for Captures<'_> {
    fn get_num<U>(&self, pos: usize) -> U
    where
        U: FromStr,
        <U as FromStr>::Err: Debug,
    {
        self.get(pos)
            .expect("Should get px")
            .as_str()
            .parse::<U>()
            .expect("Capture should be int")
    }
}

pub struct UPair<T> {
    a: T,
    b: T,
}

impl<T: Ord> UPair<T> {
    pub fn new(a: T, b: T) -> Self {
        if a < b {
            Self { a, b }
        } else {
            Self { a: b, b: a }
        }
    }

    pub fn ref_a(&self) -> &T {
        &self.a
    }

    pub fn ref_b(&self) -> &T {
        &self.b
    }
}

impl<T: Clone> Clone for UPair<T> {
    fn clone(&self) -> Self {
        Self {
            a: self.a.clone(),
            b: self.b.clone(),
        }
    }
}

impl<T: Copy> Copy for UPair<T> {}

impl<T: Debug> Debug for UPair<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "UnorderedPair {{ {:?}, {:?} }}", self.a, self.b)
    }
}

impl<T: Default + Ord> Default for UPair<T> {
    fn default() -> Self {
        Self::new(T::default(), T::default())
    }
}

impl<T: Ord> From<(T, T)> for UPair<T> {
    fn from(t: (T, T)) -> Self {
        Self::new(t.0, t.1)
    }
}

impl<T: PartialEq<T>> PartialEq<UPair<T>> for UPair<T> {
    fn eq(&self, rhs: &Self) -> bool {
        self.a == rhs.a && self.b == rhs.b
    }
}

impl<T: Eq> Eq for UPair<T> {}

impl<T: PartialOrd> PartialOrd for UPair<T> {
    fn partial_cmp(&self, rhs: &Self) -> Option<Ordering> {
        match self.a.partial_cmp(&rhs.a) {
            Some(Ordering::Equal) => self.b.partial_cmp(&rhs.b),
            v => v,
        }
    }
}

impl<T: Ord> Ord for UPair<T> {
    fn cmp(&self, rhs: &Self) -> std::cmp::Ordering {
        match self.a.cmp(&rhs.a) {
            Ordering::Equal => self.b.cmp(&rhs.b),
            v => v,
        }
    }
}

impl<T: Hash> Hash for UPair<T> {
    fn hash<H: Hasher>(&self, hasher: &mut H) {
        self.a.hash(hasher);
        self.b.hash(hasher);
    }
}

pub struct UniqueStrIdMapper<'a> {
    map: HashMap<&'a str, usize>,
    next_id: usize,
}

impl<'a> Default for UniqueStrIdMapper<'a> {
    fn default() -> Self {
        Self::new()
    }
}

impl<'a> UniqueStrIdMapper<'a> {
    pub fn new() -> Self {
        Self {
            map: HashMap::new(),
            next_id: 0,
        }
    }

    pub fn id(&mut self, name: &'a str) -> usize {
        *self.map.entry(name).or_insert_with(|| {
            let id = self.next_id;
            self.next_id += 1;
            id
        })
    }

    pub fn count(&self) -> usize {
        self.next_id
    }
}

pub fn octal_as_decimal(mut n: usize) -> usize {
    let mut result = 0;
    let mut place = 1;
    while n > 0 {
        result += (n % 8) * place; // take the lowest octal digit
        n /= 8;
        place *= 10; // write it at the next decimal place
    }
    result
}

/// Replace every decimal digit `from` in `n` with `to` (both 0-9)
pub fn replace_digits(mut n: usize, from: usize, to: usize) -> usize {
    assert!(from < 10 && to < 10, "digits must be 0-9");
    let mut result = 0;
    let mut place = 1;
    loop {
        let d = n % 10;
        result += if d == from { to } else { d } * place;
        n /= 10;
        place *= 10;
        if n == 0 {
            break;
        }
    }
    result
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn replace_digits_works() {
        assert_eq!(replace_digits(101, 1, 8), 808);
        assert_eq!(replace_digits(1234, 5, 9), 1234);
        assert_eq!(replace_digits(1000, 0, 7), 1777);
        assert_eq!(replace_digits(0, 0, 3), 3);
        assert_eq!(replace_digits(1221, 2, 1), 1111);
    }

    #[test]
    fn point_indexing_works() {
        let mut map = vec![vec![1, 2, 3], vec![4, 5, 6]];
        assert_eq!(map[Point(1, 2)], 6);
        map[Point(0, 1)] = 9;
        assert_eq!(map[0][1], 9);
        assert_eq!(map.points_iter().map(|p| map[p]).sum::<i32>(), 28);
    }

    #[test]
    fn iadd_works() {
        assert_eq!(iadd(12, -6), 6);
        assert_eq!(iadd(12, 6), 18);
        assert_eq!(iadd64(12, -6), 6);
        assert_eq!(iadd64(12, 6), 18);
    }

    #[test]
    fn octal_as_decimal_works() {
        assert_eq!(octal_as_decimal(0), 0);
        assert_eq!(octal_as_decimal(7), 7);
        assert_eq!(octal_as_decimal(8), 10);
        assert_eq!(octal_as_decimal(64), 100);
        assert_eq!(octal_as_decimal(511), 777);
    }

    #[test]
    fn test_dir_neighbors() {
        let bounds = Bounds(4, 4);
        let point = Point(2, 4);

        let neighbors = Dir::neighbors(point, bounds);
        let expected = vec![
            Point(1, 4), // Up
            Point(3, 4), // Down
            Point(2, 3), // Left
                         // Right excluded because on edge
        ];

        assert_eq!(neighbors.into_iter().collect::<Vec<_>>(), expected);
    }

    #[test]
    fn test_dir_ineighbors() {
        let point = IPoint(0, 2);

        let neighbors = Dir::ineighbors(point);
        let expected = vec![
            IPoint(-1, 2), // Up
            IPoint(1, 2),  // Down
            IPoint(0, 1),  // Left
            IPoint(0, 3),  // Right
        ];

        assert_eq!(neighbors.into_iter().collect::<Vec<_>>(), expected);
    }

    #[test]
    fn test_dir_cw() {
        assert_eq!(Dir::Up.cw(), Dir::Right);
        assert_eq!(Dir::Right.cw(), Dir::Down);
        assert_eq!(Dir::Down.cw(), Dir::Left);
        assert_eq!(Dir::Left.cw(), Dir::Up);
    }

    #[test]
    fn test_dir_ccw() {
        assert_eq!(Dir::Up.ccw(), Dir::Left);
        assert_eq!(Dir::Left.ccw(), Dir::Down);
        assert_eq!(Dir::Down.ccw(), Dir::Right);
        assert_eq!(Dir::Right.ccw(), Dir::Up);
    }

    #[test]
    fn test_dir_next() {
        let bounds = Bounds(4, 4);
        let point = Point(2, 2);

        assert_eq!(Dir::Up.next(point, bounds), Some(Point(1, 2)));
        assert_eq!(Dir::Down.next(point, bounds), Some(Point(3, 2)));
        assert_eq!(Dir::Left.next(point, bounds), Some(Point(2, 1)));
        assert_eq!(Dir::Right.next(point, bounds), Some(Point(2, 3)));

        // Out of bounds
        assert_eq!(Dir::Up.next(Point(0, 2), bounds), None);
        assert_eq!(Dir::Left.next(Point(2, 0), bounds), None);
        assert_eq!(Dir::Down.next(Point(4, 2), bounds), None);
        assert_eq!(Dir::Right.next(Point(2, 4), bounds), None);
    }

    #[test]
    fn test_dir_inext() {
        let point = IPoint(2, 2);

        assert_eq!(Dir::Up.inext(point), IPoint(1, 2));
        assert_eq!(Dir::Down.inext(point), IPoint(3, 2));
        assert_eq!(Dir::Left.inext(point), IPoint(2, 1));
        assert_eq!(Dir::Right.inext(point), IPoint(2, 3));
    }

    #[test]
    fn test_dir_ext_neighbors() {
        let bounds = Bounds(4, 4);
        let point = Point(2, 4);

        let neighbors = DirExt::neighbors(point, bounds);
        let expected = vec![
            Point(1, 4), // Up
            Point(1, 3), // UpLeft
            // UpRight excluded
            Point(3, 4), // Down
            Point(3, 3), // DownLeft
            // DownRight excluded
            Point(2, 3), // Left
                         // Right excluded
        ];

        assert_eq!(neighbors.into_iter().collect::<Vec<_>>(), expected);
    }

    #[test]
    fn test_dir_ext_ineighbors() {
        let point = IPoint(0, 2);

        let neighbors = DirExt::ineighbors(point);
        let expected = vec![
            IPoint(-1, 2), // Up
            IPoint(-1, 1), // UpLeft
            IPoint(-1, 3), // UpRight
            IPoint(1, 2),  // Down
            IPoint(1, 1),  // DownLeft
            IPoint(1, 3),  // DownRight
            IPoint(0, 1),  // Left
            IPoint(0, 3),  // Right
        ];

        assert_eq!(neighbors.into_iter().collect::<Vec<_>>(), expected);
    }

    #[test]
    fn test_dir_ext_next() {
        let bounds = Bounds(4, 4);
        let point = Point(2, 2);

        assert_eq!(DirExt::Up.next(point, bounds), Some(Point(1, 2)));
        assert_eq!(DirExt::UpLeft.next(point, bounds), Some(Point(1, 1)));
        assert_eq!(DirExt::UpRight.next(point, bounds), Some(Point(1, 3)));
        assert_eq!(DirExt::Down.next(point, bounds), Some(Point(3, 2)));
        assert_eq!(DirExt::DownLeft.next(point, bounds), Some(Point(3, 1)));
        assert_eq!(DirExt::DownRight.next(point, bounds), Some(Point(3, 3)));
        assert_eq!(DirExt::Left.next(point, bounds), Some(Point(2, 1)));
        assert_eq!(DirExt::Right.next(point, bounds), Some(Point(2, 3)));

        // Out of bounds
        assert_eq!(DirExt::Up.next(Point(0, 2), bounds), None);
        assert_eq!(DirExt::UpLeft.next(Point(0, 0), bounds), None);
    }

    #[test]
    fn test_dir_ext_inext() {
        let point = IPoint(2, 2);

        assert_eq!(DirExt::Up.inext(point), IPoint(1, 2));
        assert_eq!(DirExt::UpLeft.inext(point), IPoint(1, 1));
        assert_eq!(DirExt::UpRight.inext(point), IPoint(1, 3));
        assert_eq!(DirExt::Down.inext(point), IPoint(3, 2));
        assert_eq!(DirExt::DownLeft.inext(point), IPoint(3, 1));
        assert_eq!(DirExt::DownRight.inext(point), IPoint(3, 3));
        assert_eq!(DirExt::Left.inext(point), IPoint(2, 1));
        assert_eq!(DirExt::Right.inext(point), IPoint(2, 3));
    }
}
