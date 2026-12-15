use std::{fs, ops::Add, time::Instant};

fn main() {
  let input = fs::read_to_string("data/day09.txt").expect("Unable to load input file");

  let part1_start = Instant::now();
  let part1_ans = part1(&input);
  println!("Part 1 time: {:.2?}", part1_start.elapsed());
  println!("Part 1 ans: {:?}", part1_ans);

  let part2_start = Instant::now();
  let part2_ans = part2(&input);
  println!("Part 2 time: {:.2?}", part2_start.elapsed());
  println!("Part 2 ans: {:?}", part2_ans);
}

fn part1(input: &str) -> u64 {
  let mut grid = Grid::new(input).expect("bad input");
  assert!(grid.propagate(), "contradiction");
  grid.score()
}

fn part2(input: &str) -> u64 {
  Grid::new(input)
    .and_then(Grid::solve)
    .expect("no solution")
    .score()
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

const DIRS: [Point; 4] = [UP, DOWN, LEFT, RIGHT];
const ALL: [Trace; 6] = [
  VERTICAL, HORIZONTAL, DOWN_RIGHT, DOWN_LEFT, UP_RIGHT, UP_LEFT,
];

#[derive(Clone)]
struct Grid {
  tiles: Vec<Trace>,
  width: i64,
  edges: Vec<Option<bool>>,
  parent: Vec<usize>,
  size: Vec<usize>,
  total: usize,
  queue: Vec<usize>,
}

impl Grid {
  /// None if the given traces contradict each other
  fn new(input: &str) -> Option<Self> {
    let width = input.lines().next()?.len() as i64;
    let tiles: Vec<Trace> = input.lines().flat_map(|l| l.chars()).collect();
    let n = tiles.len();
    let mut grid = Grid {
      total: tiles.iter().filter(|&&t| t != OBSTRUCTION).count(),
      edges: vec![None; 2 * n],
      parent: (0..n).collect(),
      size: vec![1; n],
      queue: (0..n).collect(),
      tiles,
      width,
    };
    for i in 0..n {
      for d in DIRS {
        // obstructions and given traces fix their edges
        if let Some(open) = is_open(grid.tiles[i], d) {
          if !grid.set(i, d, open) {
            return None;
          }
        }
      }
    }
    Some(grid)
  }

  fn neighbour(&self, i: usize, d: Point) -> Option<usize> {
    let p = Point(i as i64 % self.width, i as i64 / self.width) + d;
    let j = p.1 * self.width + p.0;
    let inside = p.0 >= 0 && p.0 < self.width && j >= 0 && j < self.tiles.len() as i64;
    inside.then_some(j as usize)
  }

  fn edge_id(&self, i: usize, d: Point) -> Option<usize> {
    let j = self.neighbour(i, d)?;
    Some(match d {
      RIGHT => 2 * i,
      DOWN => 2 * i + 1,
      LEFT => 2 * j,
      _ => 2 * j + 1,
    })
  }

  fn edge(&self, i: usize, d: Point) -> Option<bool> {
    self.edge_id(i, d).map_or(Some(false), |e| self.edges[e])
  }

  fn find(&mut self, mut i: usize) -> usize {
    while self.parent[i] != i {
      self.parent[i] = self.parent[self.parent[i]];
      i = self.parent[i];
    }
    i
  }

  fn set(&mut self, i: usize, d: Point, on: bool) -> bool {
    let Some(e) = self.edge_id(i, d) else {
      return !on;
    };
    if let Some(old) = self.edges[e] {
      return old == on;
    }
    self.edges[e] = Some(on);
    let j = self.neighbour(i, d).unwrap();
    self.queue.push(i);
    self.queue.push(j);
    if on {
      let (a, b) = (self.find(i), self.find(j));
      if a == b {
        return self.size[a] == self.total; // only the final loop may close
      }
      self.parent[a] = b;
      self.size[b] += self.size[a];
    }
    true
  }

  fn propagate(&mut self) -> bool {
    while let Some(i) = self.queue.pop() {
      if self.tiles[i] == OBSTRUCTION {
        continue;
      }
      let sides = DIRS.map(|d| self.edge(i, d));
      let on = sides.iter().filter(|&&s| s == Some(true)).count();
      let off = sides.iter().filter(|&&s| s == Some(false)).count();
      if on > 2 || off > 2 {
        return false;
      }
      if on == 2 || off == 2 {
        for (d, side) in DIRS.into_iter().zip(sides) {
          if side.is_none() && !self.set(i, d, off == 2) {
            return false;
          }
        }
      }
    }
    true
  }

  fn deduce_loop(&mut self) -> bool {
    loop {
      if !self.propagate() {
        return false;
      }
      let mut changed = false;
      for i in 0..self.tiles.len() {
        for d in [RIGHT, DOWN] {
          let Some(j) = self.neighbour(i, d) else {
            continue;
          };
          if self.edge(i, d).is_some() {
            continue;
          }
          let (a, b) = (self.find(i), self.find(j));
          if a == b && self.size[a] < self.total {
            if !self.set(i, d, false) {
              return false;
            }
            changed = true;
          }
        }
      }
      if !changed {
        return true;
      }
    }
  }

  fn solve(mut self) -> Option<Grid> {
    if !self.deduce_loop() {
      return None;
    }
    let unknown = (0..self.tiles.len())
      .flat_map(|i| [(i, RIGHT), (i, DOWN)])
      .find(|&(i, d)| self.edge(i, d).is_none());

    match unknown {
      None => {
        let root = self.find(self.tiles.iter().position(|&t| t != OBSTRUCTION)?);
        (self.size[root] == self.total).then_some(self)
      }
      Some((i, d)) => [true, false].into_iter().find_map(|on| {
        let mut universe = self.clone();
        if universe.set(i, d, on) {
          universe.solve()
        } else {
          None
        }
      }),
    }
  }

  fn score(&self) -> u64 {
    let mut sum = 0;
    for (i, &t) in self.tiles.iter().enumerate() {
      if t == OBSTRUCTION {
        continue;
      }
      let sides = DIRS.map(|d| self.edge(i, d));
      let shape = ALL.into_iter().find(|&s| {
        DIRS
          .into_iter()
          .zip(sides)
          .all(|(d, side)| is_open(s, d) == side)
      });
      if let Some(s) = shape {
        let factor = 1 + i as i64 / self.width + 1000 * (i as i64 % self.width);
        sum += print_time(s) as u64 * factor as u64;
      }
    }
    sum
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
