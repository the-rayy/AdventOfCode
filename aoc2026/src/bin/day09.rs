use std::{collections::HashMap, fs, ops::Add, time::Instant};

fn main() {
  let input = fs::read_to_string("data/day09.txt").expect("Unable to load input file");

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
  let mut grid = Grid::new(input);
  while grid.repair() {}
  grid.score() as u64
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct Point(i64, i64);
const UP: Point = Point(0, -1);
const DOWN: Point = Point(0, 1);
const RIGHT: Point = Point(1, 0);
const LEFT: Point = Point(-1, 0);
type Trace = char;
const DOWN_RIGHT: Trace = 'F';
const DOWN_LEFT: Trace = '7';
const UP_RIGHT: Trace = 'L';
const UP_LEFT: Trace = 'J';
const OBSTRUCTION: Trace = '#';
const DAMAGED: Trace = '.';
const VERTICAL: Trace = '|';
const HORIZONTAL: Trace = '-';

impl Add for Point {
  type Output = Point;

  fn add(self, other: Point) -> Point {
    Point(self.0 + other.0, self.1 + other.1)
  }
}

fn is_open(t: Trace, dir: Point) -> Option<bool> {
  match (t, dir) {
    (OBSTRUCTION, _) => Some(false),
    (DAMAGED, _) => None,
    (DOWN_RIGHT, DOWN) => Some(true),
    (DOWN_RIGHT, RIGHT) => Some(true),
    (DOWN_LEFT, DOWN) => Some(true),
    (DOWN_LEFT, LEFT) => Some(true),
    (UP_RIGHT, UP) => Some(true),
    (UP_RIGHT, RIGHT) => Some(true),
    (UP_LEFT, UP) => Some(true),
    (UP_LEFT, LEFT) => Some(true),
    (VERTICAL, UP) => Some(true),
    (VERTICAL, DOWN) => Some(true),
    (HORIZONTAL, LEFT) => Some(true),
    (HORIZONTAL, RIGHT) => Some(true),
    _ => Some(false),
  }
}

struct Grid {
  grid: HashMap<Point, Trace>,
}

impl Grid {
  fn new(input: &str) -> Self {
    let grid = input
      .lines()
      .enumerate()
      .map(|(y, line)| {
        line
          .chars()
          .enumerate()
          .map(move |(x, c)| (Point(x as i64, y as i64), c))
      })
      .flatten()
      .collect();
    Self { grid }
  }

  fn get(&self, p: Point) -> Trace {
    *self.grid.get(&p).unwrap_or(&OBSTRUCTION)
  }

  fn repair(&mut self) -> bool {
    let damaged: Vec<Point> = self
      .grid
      .iter()
      .filter(|(_, t)| **t == DAMAGED)
      .map(|(p, _)| *p)
      .collect();

    let mut changed = false;

    for p in damaged {
      let top = self.get(p + UP);
      let top = is_open(top, DOWN);
      let bottom = self.get(p + DOWN);
      let bottom = is_open(bottom, UP);
      let left = self.get(p + LEFT);
      let left = is_open(left, RIGHT);
      let right = self.get(p + RIGHT);
      let right = is_open(right, LEFT);

      let new_trace = if vec![top, bottom, left, right]
        .iter()
        .filter(|x| **x == Some(false))
        .count()
        == 2
      {
        match (top, bottom, left, right) {
          (_, _, Some(false), Some(false)) => Some(VERTICAL),
          (Some(false), Some(false), _, _) => Some(HORIZONTAL),
          (_, Some(false), _, Some(false)) => Some(UP_LEFT),
          (_, Some(false), Some(false), _) => Some(UP_RIGHT),
          (Some(false), _, _, Some(false)) => Some(DOWN_LEFT),
          (Some(false), _, Some(false), _) => Some(DOWN_RIGHT),
          _ => None,
        }
      } else if vec![top, bottom, left, right]
        .iter()
        .filter(|x| **x == Some(true))
        .count()
        == 2
      {
        match (top, bottom, left, right) {
          (Some(true), Some(true), _, _) => Some(VERTICAL),
          (_, _, Some(true), Some(true)) => Some(HORIZONTAL),
          (Some(true), _, Some(true), _) => Some(UP_LEFT),
          (Some(true), _, _, Some(true)) => Some(UP_RIGHT),
          (_, Some(true), Some(true), _) => Some(DOWN_LEFT),
          (_, Some(true), _, Some(true)) => Some(DOWN_RIGHT),
          _ => None,
        }
      } else {
        None
      };

      if let Some(t) = new_trace {
        self.grid.insert(p, t);
        changed = true;
      }
    }

    changed
  }

  fn score(&self) -> usize {
    self
      .grid
      .iter()
      .map(|(p, t)| print_time(*t) * (1 + p.1 as usize + 1000 * p.0 as usize))
      .sum::<usize>()
  }
}

fn print_time(t: Trace) -> usize {
  match t {
    VERTICAL => 2,
    HORIZONTAL => 3,
    DOWN_RIGHT => 5,
    DOWN_LEFT => 7,
    UP_RIGHT => 11,
    UP_LEFT => 13,
    OBSTRUCTION => 0,
    DAMAGED => 0,
    _ => unreachable!(),
  }
}
