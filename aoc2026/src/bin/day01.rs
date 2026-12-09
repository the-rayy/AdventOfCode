use std::{fs, time::Instant};

use itertools::Itertools;

fn main() {
  let input = fs::read_to_string("data/day01.txt").expect("Unable to load input file");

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
  input
    .lines()
    .map(|l| l.parse::<u64>().unwrap())
    .sorted()
    .dedup_with_count()
    .sorted()
    .rev()
    .take(3)
    .map(|(_, x)| x)
    .product()
}

fn part2(input: &str) -> u64 {
  input
    .lines()
    .map(|l| l.parse::<u64>().unwrap())
    .sorted()
    .dedup_with_count()
    .sorted()
    .take(3)
    .map(|(_, x)| x)
    .product()
}
