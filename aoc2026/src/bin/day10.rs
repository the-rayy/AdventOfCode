use std::{
  collections::{HashMap, HashSet, VecDeque},
  fs,
  ops::Add,
  time::Instant,
};

use itertools::Itertools;

fn main() {
  let input = fs::read_to_string("data/day10.txt").expect("Unable to load input file");

  let part1_start = Instant::now();
  let part1_ans = part1(&input);
  println!("Part 1 time: {:.2?}", part1_start.elapsed());
  println!("Part 1 ans: {:?}", part1_ans);

  // let part2_start = Instant::now();
  // let part2_ans = part2(&input);
  // println!("Part 2 time: {:.2?}", part2_start.elapsed());
  // println!("Part 2 ans: {:?}", part2_ans);
}

fn part1(input: &str) -> u64 {
  input
    .split("\n\n")
    .map(|area| {
      let area = area
        .lines()
        .enumerate()
        .map(|(y, line)| {
          line
            .chars()
            .enumerate()
            .map(|(x, c)| (Point(x as i64, y as i64), c))
            .collect::<Vec<(Point, char)>>()
        })
        .flatten()
        .collect::<HashMap<Point, char>>();
      score(&area)
    })
    .product::<u64>() as u64
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct Point(i64, i64);
const UP: Point = Point(0, -1);
const DOWN: Point = Point(0, 1);
const RIGHT: Point = Point(1, 0);
const LEFT: Point = Point(-1, 0);
const DIRS: [Point; 4] = [UP, DOWN, LEFT, RIGHT];

impl Add for Point {
  type Output = Point;

  fn add(self, other: Point) -> Point {
    Point(self.0 + other.0, self.1 + other.1)
  }
}

const PATH: char = '.';
const ROBOT: char = '@';
const SHELTER: char = 'S';

fn score(area: &HashMap<Point, char>) -> u64 {
  area
    .iter()
    .filter(|(_, c)| **c == ROBOT)
    .map(|(p, _)| astar(area, *p))
    .sum::<u64>()
}

fn astar(area: &HashMap<Point, char>, start: Point) -> u64 {
  let mut q = VecDeque::new();
  let mut seen = HashSet::new();
  q.push_back((start, 0));

  while let Some((p, dist)) = q.pop_front() {
    if seen.contains(&p) { continue }
    let c = *area.get(&p).unwrap();
    if c == SHELTER {
      return dist;
    }
    if c == ROBOT || c == PATH {
      seen.insert(p);
      DIRS
        .iter()
        .for_each(|dir| q.push_back((p + *dir, dist + 1)));
    }
  }
  unreachable!();
}
