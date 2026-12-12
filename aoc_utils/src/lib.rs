use std::{
    cmp::Ordering,
    collections::HashMap,
    fmt::Debug,
    fmt::Display,
    hash::{Hash, Hasher},
    ops::{Add, Div, Index, IndexMut, Mul, Rem, Sub},
    str::FromStr,
};

use itertools::Itertools;
use regex::{Captures, Regex};
use tinyvec::{ArrayVec, array_vec};

/// 2D grid point: `Point(row, col)`
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, PartialOrd, Hash, Ord)]
pub struct Point(pub usize, pub usize);

impl Point {
    /// Convert to signed coords
    pub fn to_i(self) -> IPoint {
        IPoint(self.0 as i64, self.1 as i64)
    }
}

impl From<(usize, usize)> for Point {
    fn from(t: (usize, usize)) -> Self {
        Point(t.0, t.1)
    }
}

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

impl Bounds {
    /// True if the point lies within `0..=max` on both axes
    pub fn contains(&self, p: Point) -> bool {
        p.0 <= self.0 && p.1 <= self.1
    }

    /// True if the signed point lies within `0..=max` on both axes
    pub fn icontains(&self, p: IPoint) -> bool {
        p.0 >= 0 && p.1 >= 0 && p.0 <= self.0 as i64 && p.1 <= self.1 as i64
    }
}

/// 2D grid point with signed coords: `IPoint(row, col)`
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, PartialOrd, Hash)]
pub struct IPoint(pub i64, pub i64);

impl IPoint {
    /// Convert to unsigned coords, `None` if outside of `b` (including negatives)
    pub fn to_u(self, b: Bounds) -> Option<Point> {
        b.icontains(self)
            .then_some(Point(self.0 as usize, self.1 as usize))
    }
}

impl From<(i64, i64)> for IPoint {
    fn from(t: (i64, i64)) -> Self {
        IPoint(t.0, t.1)
    }
}

impl Sub for IPoint {
    type Output = Self;

    fn sub(self, rhs: Self) -> Self::Output {
        Self(self.0 - rhs.0, self.1 - rhs.1)
    }
}

/// Scale a point by a scalar
impl Mul<i64> for IPoint {
    type Output = Self;

    fn mul(self, rhs: i64) -> Self::Output {
        Self(self.0 * rhs, self.1 * rhs)
    }
}

impl Add for IPoint {
    type Output = Self;

    fn add(self, rhs: Self) -> Self::Output {
        Self(self.0 + rhs.0, self.1 + rhs.1)
    }
}

/// 4-directional navigation
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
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
    /// All 4 directions, in the same order as `neighbors`
    pub const ALL: [Dir; 4] = [Dir::Up, Dir::Down, Dir::Left, Dir::Right];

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
    /// All 8 directions, in the same order as `neighbors`
    pub const ALL: [DirExt; 8] = [
        DirExt::Up,
        DirExt::UpLeft,
        DirExt::UpRight,
        DirExt::Down,
        DirExt::DownLeft,
        DirExt::DownRight,
        DirExt::Left,
        DirExt::Right,
    ];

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

/// Parse str to i64
pub fn ifroms(s: &str) -> i64 {
    s.parse().expect("Should parse number")
}

/// Parse str to any `FromStr` type, panicking on failure
pub fn froms<T>(s: &str) -> T
where
    T: FromStr,
    <T as FromStr>::Err: Debug,
{
    s.parse().expect("Should parse")
}

/// Greatest common divisor (non-negative integers)
pub fn gcd<T>(a: T, b: T) -> T
where
    T: Copy + PartialEq + Rem<Output = T> + From<u8>,
{
    let (mut a, mut b) = (a, b);
    while b != T::from(0) {
        (a, b) = (b, a % b);
    }
    a
}

/// Least common multiple (non-negative integers)
pub fn lcm<T>(a: T, b: T) -> T
where
    T: Copy + PartialEq + Rem<Output = T> + Div<Output = T> + Mul<Output = T> + From<u8>,
{
    if a == T::from(0) || b == T::from(0) {
        return T::from(0);
    }
    a / gcd(a, b) * b
}

/// GCD of all items (0 for an empty iterator)
pub fn gcd_all<T>(items: impl IntoIterator<Item = T>) -> T
where
    T: Copy + PartialEq + Rem<Output = T> + From<u8>,
{
    items.into_iter().fold(T::from(0), gcd)
}

/// LCM of all items (1 for an empty iterator)
pub fn lcm_all<T>(items: impl IntoIterator<Item = T>) -> T
where
    T: Copy + PartialEq + Rem<Output = T> + Div<Output = T> + Mul<Output = T> + From<u8>,
{
    items.into_iter().fold(T::from(1), lcm)
}

/// Input parsing convenience methods
///
/// Methods returning a single-dimension lazy iterators; the `v` suffixed variants collect into a `Vec`
pub trait InputParse<'a> {
    /// Map function over each line
    fn mlines<F, U>(self, f: F) -> impl Iterator<Item = U>
    where
        F: FnMut(&'a str) -> U;

    /// Map function over each line, collected
    fn mlinesv<F, U>(self, f: F) -> Vec<U>
    where
        F: FnMut(&'a str) -> U;

    /// Apply regex to each line and map captures
    fn regex_mlines<F, U>(self, re: Regex, f: F) -> impl Iterator<Item = U>
    where
        F: FnMut(Captures) -> U;

    /// Apply regex to each line and map captures, collected
    fn regex_mlinesv<F, U>(self, re: Regex, f: F) -> Vec<U>
    where
        F: FnMut(Captures) -> U;

    /// Split once on `sep`, panicking if it's missing
    fn split2(self, sep: &str) -> (&'a str, &'a str);

    /// Split once on `sep` and parse both sides, e.g. `"3,4".split2_as(",")`
    fn split2_as<T>(self, sep: &str) -> (T, T)
    where
        T: FromStr,
        <T as FromStr>::Err: Debug;

    /// Parse to char grid `Vec<Vec<char>>`
    fn c_map(self) -> Vec<Vec<char>>;

    /// Parse to char grid with mapping function
    fn c_mmap<F, U>(self, f: F) -> Vec<Vec<U>>
    where
        F: FnMut(char) -> U;

    /// Split lines by whitespace to `Vec<Vec<&str>>`
    fn ws_map(self) -> Vec<Vec<&'a str>>;

    /// Split lines by whitespace and map each token
    fn ws_mmap<F, U>(self, f: F) -> Vec<Vec<U>>
    where
        F: FnMut(&'a str) -> U;

    /// Split input by double newlines
    fn blocks(self) -> impl Iterator<Item = &'a str>;

    /// Split input by double newlines, collected
    fn blocksv(self) -> Vec<&'a str>;

    /// Split by double newlines and map each block
    fn mblocks<F, U>(self, f: F) -> impl Iterator<Item = U>
    where
        F: FnMut(&'a str) -> U;

    /// Split by double newlines and map each block, collected
    fn mblocksv<F, U>(self, f: F) -> Vec<U>
    where
        F: FnMut(&'a str) -> U;
}

impl<'a> InputParse<'a> for &'a str {
    fn mlines<F, U>(self, f: F) -> impl Iterator<Item = U>
    where
        F: FnMut(&'a str) -> U,
    {
        self.lines().map(f)
    }

    fn mlinesv<F, U>(self, f: F) -> Vec<U>
    where
        F: FnMut(&'a str) -> U,
    {
        self.mlines(f).collect_vec()
    }

    fn regex_mlines<F, U>(self, re: Regex, mut f: F) -> impl Iterator<Item = U>
    where
        F: FnMut(Captures) -> U,
    {
        self.lines()
            .map(move |l| re.captures(l).map(&mut f).expect("Regex should work"))
    }

    fn regex_mlinesv<F, U>(self, re: Regex, f: F) -> Vec<U>
    where
        F: FnMut(Captures) -> U,
    {
        self.regex_mlines(re, f).collect_vec()
    }

    fn split2(self, sep: &str) -> (&'a str, &'a str) {
        self.split_once(sep).expect("Should split")
    }

    fn split2_as<T>(self, sep: &str) -> (T, T)
    where
        T: FromStr,
        <T as FromStr>::Err: Debug,
    {
        let (a, b) = self.split2(sep);
        (froms(a.trim()), froms(b.trim()))
    }

    fn c_map(self) -> Vec<Vec<char>> {
        self.lines().map(|l| l.chars().collect_vec()).collect_vec()
    }

    fn c_mmap<F, U>(self, mut f: F) -> Vec<Vec<U>>
    where
        F: FnMut(char) -> U,
    {
        self.lines()
            .map(|l| l.chars().map(&mut f).collect_vec())
            .collect_vec()
    }

    fn ws_map(self) -> Vec<Vec<&'a str>> {
        self.lines()
            .map(|l| l.split_whitespace().collect_vec())
            .collect_vec()
    }

    fn ws_mmap<F, U>(self, mut f: F) -> Vec<Vec<U>>
    where
        F: FnMut(&'a str) -> U,
    {
        self.lines()
            .map(|l| l.split_whitespace().map(&mut f).collect_vec())
            .collect_vec()
    }

    fn blocks(self) -> impl Iterator<Item = &'a str> {
        self.split("\n\n")
    }

    fn blocksv(self) -> Vec<&'a str> {
        self.blocks().collect_vec()
    }

    fn mblocks<F, U>(self, f: F) -> impl Iterator<Item = U>
    where
        F: FnMut(&'a str) -> U,
    {
        self.split("\n\n").map(f)
    }

    fn mblocksv<F, U>(self, f: F) -> Vec<U>
    where
        F: FnMut(&'a str) -> U,
    {
        self.mblocks(f).collect_vec()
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

/// Print any grid of `Display` items, one row per line
pub fn print_grid<T: Display>(map: &[Vec<T>]) {
    for row in map {
        for item in row {
            print!("{}", item);
        }
        println!();
    }
}

// Convenience methods for working with maps
pub trait MapUtils {
    // Grid boundaries (max row, max col); panics on an empty grid
    fn bounds(&self) -> Bounds;

    // Iterate over all points in the map without allocating
    fn points(&self) -> impl Iterator<Item = Point>;

    // Get list of all points in the map
    fn pointsv(&self) -> Vec<Point>;
}

impl<T> MapUtils for [Vec<T>] {
    fn bounds(&self) -> Bounds {
        Bounds(self.len() - 1, self[0].len() - 1)
    }

    fn points(&self) -> impl Iterator<Item = Point> {
        self.iter()
            .enumerate()
            .flat_map(|(x, v)| (0..v.len()).map(move |y| Point(x, y)))
    }

    fn pointsv(&self) -> Vec<Point> {
        self.points().collect_vec()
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

impl<T> UPair<T> {
    /// Const constructor for statics/consts. Caller must ensure `a <= b`;
    /// otherwise equality/hash with pairs built via `new` will be wrong.
    pub const fn new_sorted(a: T, b: T) -> Self {
        Self { a, b }
    }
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

    #[allow(clippy::useless_vec)]
    #[test]
    fn point_indexing_works() {
        let mut map = vec![vec![1, 2, 3], vec![4, 5, 6]];
        assert_eq!(map[Point(1, 2)], 6);
        map[Point(0, 1)] = 9;
        assert_eq!(map[0][1], 9);
        assert_eq!(map.points().map(|p| map[p]).sum::<i32>(), 28);
    }

    #[test]
    fn split2_works() {
        assert_eq!("a: b".split2(": "), ("a", "b"));
        assert_eq!("3, 4".split2_as::<usize>(","), (3, 4));
        assert_eq!(Point::from("3,4".split2_as(",")), Point(3, 4));
    }

    #[test]
    fn gcd_lcm_works() {
        assert_eq!(gcd(12u64, 18), 6);
        assert_eq!(gcd(7usize, 0), 7);
        assert_eq!(lcm(4u64, 6), 12);
        assert_eq!(lcm(0u64, 6), 0);
        assert_eq!(lcm_all([2usize, 3, 4]), 12);
        assert_eq!(gcd_all([12i64, 18, 24]), 6);
    }

    #[test]
    fn point_conversions_work() {
        let map = vec![vec![0; 5]; 3];
        let b = map.bounds();
        assert_eq!(b, Bounds(2, 4));
        assert_eq!(Point(1, 2).to_i(), IPoint(1, 2));
        assert!(b.contains(Point(2, 4)) && !b.contains(Point(3, 0)));
        assert!(b.icontains(IPoint(2, 4)) && !b.icontains(IPoint(0, -1)));
        assert_eq!(IPoint(2, 4).to_u(b), Some(Point(2, 4)));
        assert_eq!(IPoint(3, 0).to_u(b), None);
        assert_eq!(IPoint(0, -1).to_u(b), None);
        assert_eq!(IPoint(5, 5) - IPoint(2, 1), IPoint(3, 4));
        assert_eq!(IPoint(1, -2) * 3, IPoint(3, -6));
    }

    #[test]
    fn all_dirs_match_neighbors() {
        let p = IPoint(5, 5);
        let n = Dir::ineighbors(p);
        assert!(Dir::ALL.iter().zip(n).all(|(d, q)| d.inext(p) == q));
        let n = DirExt::ineighbors(p);
        let all = DirExt::ALL.map(|d| d.inext(p));
        assert!(all.iter().all(|q| n.contains(q)) && all.len() == n.len());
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
