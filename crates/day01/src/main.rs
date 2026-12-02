use std::{cmp::Reverse, collections::BinaryHeap};

use common::{BufReadRecordsExt as _, input_file};

fn preprocess_input() -> anyhow::Result<[u16; 1000]> {
  let input = input_file!()
    .open()?
    .records(b'\n')
    .try_map(|l| usize::from_ascii_bytes(l.trim_ascii_end()).map_err(anyhow::Error::from));
  let mut crates = [0u16; 1000];
  for id in input {
    let id = id?;
    crates[id] += 1;
  }
  Ok(crates)
}

fn solve<T: Ord>(crates: &[u16; 1000], map: impl Fn(u16) -> T) -> u32 {
  let mut heap = BinaryHeap::new();
  for (i, c) in crates.iter().enumerate() {
    if *c != 0 {
      heap.push((map(*c), i as u32));
    }
  }

  let mut product = 1;
  for _ in 0..3 {
    product *= heap.pop().map_or(0, |c| c.1);
  }

  product
}

fn part_one(crates: &[u16; 1000]) -> u32 {
  solve(crates, |n| n)
}

fn part_two(crates: &[u16; 1000]) -> u32 {
  solve(crates, Reverse)
}

fn main() -> anyhow::Result<()> {
  let crates = preprocess_input()?;
  println!("Part One: {}", part_one(&crates));
  println!("Part Two: {}", part_two(&crates));
  Ok(())
}

#[cfg(test)]
mod tests {
  use crate::*;

  #[test]
  fn part_one_sample() -> anyhow::Result<()> {
    assert_eq!(part_one(&preprocess_input()?), 186276);
    Ok(())
  }

  #[test]
  fn part_two_sample() -> anyhow::Result<()> {
    assert_eq!(part_two(&preprocess_input()?), 193050);
    Ok(())
  }
}
