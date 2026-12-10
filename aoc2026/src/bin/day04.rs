use std::{fs, time::Instant};

use itertools::Itertools;

fn main() {
  let input = fs::read_to_string("data/day04.txt").expect("Unable to load input file");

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
  input.lines().map(min_instr).sum::<u64>()
}

fn part2(input: &str) -> u64 {
  min_instr(&input.replace("\n", ""))
}

fn min_instr(barcode: &str) -> u64 {
  for i in 1..barcode.len() {
    if check(barcode, i) {
      return i as u64;
    }
  }

  barcode.len() as u64
}

fn check(barcode: &str, i: usize) -> bool {
  let parts = barcode.len() / i + 1;
  for j in 0..parts + 1 {
    if barcode
      .chars()
      .enumerate()
      .filter(|(pos, c)| pos % i == j && *c != '?')
      .map(|(_, c)| c)
      .sorted()
      .dedup()
      .count()
      > 1
    {
      return false;
    }
  }
  true
}
