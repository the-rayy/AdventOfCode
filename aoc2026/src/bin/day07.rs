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
  let mut known: HashMap<String, Point> = HashMap::new();
  let mut relatives: Vec<Relative> = Vec::new();
  let mut betweens: Vec<Between> = Vec::new();

  for line in input.lines() {
    if line.contains("is at") {
      let (k, v) = parse_known(line);
      known.insert(k, v);
    }
    if line.contains("from") {
      let rel = parse_relative(line);
      relatives.push(rel);
    }
    if line.contains("between") {
      let bet = parse_between(line);
      betweens.push(bet);
    }
  }

  let target = "SHOVEL";
  while !known.contains_key(target) {
    let mut relatives_todelete = vec![];
    for (i, (start, point, end)) in relatives.iter().enumerate() {
      if known.contains_key(start) && !known.contains_key(end) {
        let start = known.get(start).unwrap();
        let end_pos = (start.0 - point.0, start.1 - point.1);
        known.insert(end.clone(), end_pos);
        relatives_todelete.push(i);
      }
      if !known.contains_key(start) && known.contains_key(end) {
        let end = known.get(end).unwrap();
        let start_pos = (end.0 + point.0, end.1 + point.1);
        known.insert(start.clone(), start_pos);
        relatives_todelete.push(i);
      }
    }

    let mut betweens_todelete = vec![];
    for (i, (start, mid, end)) in betweens.iter().enumerate() {
      if known.contains_key(start) && !known.contains_key(mid) && known.contains_key(end) {
        let start = known.get(start).unwrap();
        let end = known.get(end).unwrap();
        let mid_pos = ((start.0 + end.0)/2, (start.1 + end.1)/2);
        known.insert(mid.clone(), mid_pos);
        betweens_todelete.push(i);
      }
    }
  }

  known.get(target).unwrap().clone()
}

#[derive(Clone)]
enum Location {
  ABSOLUTE(i64, i64),
  RELATIVE(i64, i64, String),
  BETWEEN(String, String),
}

type Point = (i64, i64);
type Relative = (String, Point, String);
type Between = (String, String, String);

fn parse_known(input: &str) -> (String, Point) {
  let input = input.replace(" is at ", ",");
  let mut input = input.split(",");
  let id = input.next().unwrap().to_string();
  let p = (
    input.next().unwrap().parse().unwrap(),
    input.next().unwrap().parse().unwrap(),
  );
  (id, p)
}

fn parse_relative(input: &str) -> Relative {
  let input = input.replace(" is ", ",").replace(" from ", ",");
  let mut input = input.split(",");
  let start = input.next().unwrap().to_string();
  let p = (
    input.next().unwrap().parse().unwrap(),
    input.next().unwrap().parse().unwrap(),
  );
  let end = input.next().unwrap().to_string();
  (start, p, end)
}

fn parse_between(input: &str) -> Between {
  let input = input.replace(" is between ", ",").replace(" and ", ",");
  let mut input = input.split(",");
  let mid = input.next().unwrap().to_string();
  let start = input.next().unwrap().to_string();
  let end = input.next().unwrap().to_string();
  (start, mid, end)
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
