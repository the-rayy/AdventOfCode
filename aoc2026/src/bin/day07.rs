use std::{collections::HashMap, fs, time::Instant};

use itertools::Itertools;

fn main() {
  let input = fs::read_to_string("data/day07.txt").expect("Unable to load input file");

  let part1_start = Instant::now();
  let part1_ans = part1(&input);
  println!("Part 1 time: {:.2?}", part1_start.elapsed());
  println!("Part 1 ans: {},{}", part1_ans.0, part1_ans.1);

  // let part2_start = Instant::now();
  // let part2_ans = part2(&input);
  // println!("Part 2 time: {:.2?}", part2_start.elapsed());
  // println!("Part 2 ans: {:?}", part2_ans);
}

fn part1(input: &str) -> (i64, i64) {
  let instr = input
    .lines()
    .map(|line| {
      let mut s = line.split(" is ");
      (
        s.next().unwrap().to_string(),
        Location::from_string(s.next().unwrap()),
      )
    })
    .collect::<HashMap<String, Location>>();

  let mut solver = Instructions(instr);
  solver.find("SHOVEL")
}

#[derive(Clone)]
enum Location {
  ABSOLUTE(i64, i64),
  RELATIVE(i64, i64, String),
  BETWEEN(String, String),
}

impl Location {
  fn from_string(s: &str) -> Self {
    if s.starts_with("at") {
      let mut s = s[3..].split(",");
      Self::ABSOLUTE(
        s.next().unwrap().parse().unwrap(),
        s.next().unwrap().parse().unwrap(),
      )
    } else if s.contains("from") {
      let s = s.replace(" from ", ",");
      let mut s = s.split(",");
      Self::RELATIVE(
        s.next().unwrap().parse().unwrap(),
        s.next().unwrap().parse().unwrap(),
        s.next().unwrap().to_string(),
      )
    } else if s.starts_with("between") {
      let mut s = s[8..].split(" and ");
      Self::BETWEEN(s.next().unwrap().to_string(), s.next().unwrap().to_string())
    } else {
      unreachable!()
    }
  }
}

struct Instructions(HashMap<String, Location>);

impl Instructions {
  fn find(&mut self, target: &str) -> (i64, i64) {
    match self.0.get(target).unwrap().clone() {
      Location::ABSOLUTE(x, y) => (x, y),
      Location::RELATIVE(x, y, rel) => {
        let (rel_x, rel_y) = self.find(&rel);
        (x + rel_x, y + rel_y)
      }
      Location::BETWEEN(rel1, rel2) => {
        let (rel1_x, rel1_y) = self.find(&rel1);
        let (rel2_x, rel2_y) = self.find(&rel2);
        (((rel1_x + rel2_x) / 2), ((rel1_y + rel2_y) / 2))
      }
    }
  }
}
