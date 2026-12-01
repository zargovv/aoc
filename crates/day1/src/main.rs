use std::{cmp::Reverse, collections::BinaryHeap};

use common::{BufReadRecordsExt as _, open};
use common_macros::file_kind;

fn solve<T: Ord>(map: impl Fn(u16) -> T) -> anyhow::Result<u32> {
  let input = open(file_kind!())?
    .records(b'\n')
    .try_map(|l| usize::from_ascii_bytes(l.trim_ascii_end()).map_err(anyhow::Error::from));
  let mut crates = [0u16; 1000];
  for id in input {
    let id = id?;
    crates[id] += 1;
  }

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

  Ok(product)
}

fn part_one() -> anyhow::Result<u32> {
  solve(|n| n)
}

fn part_two() -> anyhow::Result<u32> {
  solve(Reverse)
}

fn main() -> anyhow::Result<()> {
  println!("Part One: {}", part_one()?);
  println!("Part Two: {}", part_two()?);
  Ok(())
}

#[cfg(test)]
mod tests {
  use crate::*;

  #[test]
  fn part_one_sample() -> anyhow::Result<()> {
    assert_eq!(part_one()?, 186276);
    Ok(())
  }

  #[test]
  fn part_two_sample() -> anyhow::Result<()> {
    assert_eq!(part_two()?, 193050);
    Ok(())
  }
}
