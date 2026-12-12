use std::{fs, time::Instant};

use itertools::Itertools;

fn main() {
  let input = fs::read_to_string("data/day08.txt").expect("Unable to load input file");

  let part1_start = Instant::now();
  let part1_ans = part1(&input);
  println!("Part 1 time: {:.2?}", part1_start.elapsed());
  println!("Part 1 ans: {:?}", part1_ans);

  // let part2_start = Instant::now();
  // let part2_ans = part2(&input);
  // println!("Part 2 time: {:.2?}", part2_start.elapsed());
  // println!("Part 2 ans: {:?}", part2_ans);
}

fn part1(input: &str) -> String {
  let mut input = input.lines();
  let seed = input.next().unwrap().strip_prefix("Seed: ").unwrap();
  let password_start = input
    .next()
    .unwrap()
    .strip_prefix("Password start: ")
    .unwrap()
    .parse::<usize>()
    .unwrap();
  let password_length = input
    .next()
    .unwrap()
    .strip_prefix("Password length: ")
    .unwrap()
    .parse::<usize>()
    .unwrap();

    let mut password = seed.to_string();
    let mut step = 0;

    while password.len() < password_start + password_length {
      let tail = &password.chars().skip(step).take(step+1).collect::<String>();
      let tail = tail.chars().rev().collect::<String>();
      password.push_str(&tail);
      step += 1;
    }

    password[password_start-1..password_start+password_length-1].to_string()
}
