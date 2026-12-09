use std::{collections::HashMap, fs, time::Instant};

use itertools::Itertools;

fn main() {
  let input = fs::read_to_string("data/day02.txt").expect("Unable to load input file");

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
  let waypoints: Vec<(char, i64)> =
    vec![('r', 0), ('o', 1), ('y', 2), ('g', 3), ('b', 4), ('v', 5)];
  let waypoints: HashMap<char, i64> = HashMap::from_iter(waypoints.into_iter());
  let mut current = 'r';
  let mut dist: u64 = 0;

  for next in input.trim().chars() {
    let mut m = waypoints.get(&next).unwrap() - waypoints.get(&current).unwrap();
    if m <= 0 {
      m += 6
    }

    current = next;
    dist += m as u64;
  }

  dist
}

fn part2(input: &str) -> u64 {
  let counts: HashMap<char, usize> = input
    .trim()
    .chars()
    .sorted()
    .dedup_with_count()
    .map(|(count, char)| (char, count))
    .collect();

  //could calculate dist faster, but who cares...
  let mut rearranged = Vec::new();
  for x in vec!['r', 'v', 'b', 'g', 'y', 'o'] {
    for _ in 0..*counts.get(&x).unwrap_or(&0) {
      rearranged.push(x);
    }
  }
  let rearranged = rearranged.into_iter().collect::<String>();
  part1(&rearranged)
}
