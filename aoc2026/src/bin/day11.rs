use std::{fs, time::Instant};

use itertools::Itertools;

fn main() {
  let input = fs::read_to_string("data/day11.txt").expect("Unable to load input file");

  let part1_start = Instant::now();
  let part1_ans = part1(&input);
  println!("Part 1 time: {:.2?}", part1_start.elapsed());
  println!("Part 1 ans: {:?}", part1_ans);

  // let part2_start = Instant::now();
  // let part2_ans = part2(&input);
  // println!("Part 2 time: {:.2?}", part2_start.elapsed());
  // println!("Part 2 ans: {:?}", part2_ans);
}

fn part1(input: &str) -> i64 {
  input.lines().fold(2026_i64, |acc, line| {
    let line = &line[6..];
    let cleaned = line.replace("acc + ", "").replace(" if acc <", "").replace(" - acc", "").replace(" if acc >", "");
    let mut splitted = cleaned.split(" ");
    let num = splitted.next().unwrap().parse::<i64>().unwrap();
    let new_acc = if line.contains("acc + ") { acc + num } else { num - acc };
    
    if line.contains("if acc <") {
      let num = splitted.next().unwrap().parse::<i64>().unwrap();
      if acc < num { new_acc } else { acc }
    } else if line.contains("if acc >") {
      let num = splitted.next().unwrap().parse::<i64>().unwrap();
      if acc > num { new_acc } else { acc }
    } else { new_acc }

  })
}

