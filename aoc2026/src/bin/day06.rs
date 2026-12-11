use std::{fs, time::Instant};

use hashbrown::HashMap;
use itertools::Itertools;

fn main() {
  let input = fs::read_to_string("data/day06.txt").expect("Unable to load input file");

  let part1_start = Instant::now();
  let part1_ans = part1(&input);
  println!("Part 1 time: {:.2?}", part1_start.elapsed());
  println!("Part 1 ans: {:?}", part1_ans);
  //
  // let part2_start = Instant::now();
  // let part2_ans = part2(&input);
  // println!("Part 2 time: {:.2?}", part2_start.elapsed());
  // println!("Part 2 ans: {:?}", part2_ans);
}

fn part1(input: &str) -> u64 {
  let mut grid = Grid::new();

  for line in input.lines() {
    let mut s = line.split("-");
    let head = s.next().unwrap().parse::<u64>().unwrap();
    s.next().unwrap().split(",").for_each(|x| {
      let tail = x.parse::<u64>().unwrap();
      grid.connect(head, tail);
    });
  }

  while grid.0.len() != 1 {
    for x in grid.edge() {
      grid.disconnect(x)
    }
  }

  grid.0.iter().next().unwrap().0.clone()
}

#[derive(Debug)]
struct Grid(HashMap<u64, Vec<u64>>);

impl Grid {
  fn new() -> Self {
    Self(HashMap::new())
  }

  fn connect(&mut self, x1: u64, x2: u64) {
    self.0.entry(x1).or_default().push(x2);
    self.0.entry(x2).or_default().push(x1);
  }

  fn edge(&self) -> Vec<u64> {
    self
      .0
      .iter()
      .filter(|(_, v)| v.len() < 4)
      .map(|(k, _)| k)
      .cloned()
      .collect()
  }

  fn disconnect(&mut self, x: u64) {
    if let Some(neighbors) = self.0.remove(&x) {
      for n in neighbors {
        if let Some(values) = self.0.get_mut(&n) {
          values.retain(|&v| v != x);
        }
      }
    }
  }
}
