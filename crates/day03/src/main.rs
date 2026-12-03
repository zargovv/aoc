use core::ops::{Add, Sub};
use std::{collections::HashSet, io::Read};

use common::input_file;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
struct IVec2 {
  x: isize,
  y: isize,
}

impl IVec2 {
  const fn new(x: isize, y: isize) -> Self {
    Self { x, y }
  }

  /// Clockwise rotation by 90deg: `(x, y)` -> `(-y, x)`.
  const fn perp(self) -> Self {
    Self::new(-self.y, self.x)
  }
}

impl Add for IVec2 {
  type Output = Self;
  fn add(self, rhs: Self) -> Self {
    Self::new(self.x + rhs.x, self.y + rhs.y)
  }
}

impl Sub for IVec2 {
  type Output = Self;
  fn sub(self, rhs: Self) -> Self {
    Self::new(self.x - rhs.x, self.y - rhs.y)
  }
}

/// Iterates through tree positions.
fn trees(input: &[u8]) -> impl Iterator<Item = IVec2> {
  input
    .split(|b| *b == b'\n')
    .enumerate()
    .flat_map(|(row, line)| {
      line
        .iter()
        .copied()
        .enumerate()
        .filter(|(_, b)| *b == b'#')
        .map(move |(col, _)| IVec2::new(col.cast_signed(), row.cast_signed()))
    })
}

#[derive(Debug, Clone, Copy)]
struct SquareSide<'a> {
  trees: &'a HashSet<IVec2>,
  p0: IVec2,
  p1: IVec2,
}

impl<'a> SquareSide<'a> {
  fn combinations(trees: &'a HashSet<IVec2>) -> impl Iterator<Item = Self> + 'a {
    trees.iter().copied().flat_map(move |p0| {
      trees
        .iter()
        .filter(move |p| p.x > p0.x)
        .copied()
        .map(move |p1| SquareSide { trees, p0, p1 })
    })
  }

  fn exists(&self) -> bool {
    let edge = self.p1 - self.p0;

    // Each of square's side point at 90deg turn from the one before it: `d`, `d.perp()`, `-d` and
    // `-d.perp()`. Each half-open quadrant contains one of the points, with only one lying in
    // `x > 0`, `y >= 0`. Each square has one canonical side - no dedup or division by 4 needed.
    let canonical = edge.x > 0 && edge.y >= 0;

    canonical
      && self.trees.contains(&(self.p1 + edge.perp()))
      && self.trees.contains(&(self.p0 + edge.perp()))
  }
}

fn part_one(trees: &HashSet<IVec2>) -> usize {
  SquareSide::combinations(trees)
    .filter(|d| d.p0.y == d.p1.y)
    .filter(SquareSide::exists)
    .count()
}

fn part_two(trees: &HashSet<IVec2>) -> usize {
  SquareSide::combinations(trees)
    .filter(SquareSide::exists)
    .count()
}

fn main() -> std::io::Result<()> {
  let mut buf = Vec::new();
  input_file!().open()?.read_to_end(&mut buf)?;

  let trees = trees(&buf).collect::<HashSet<_>>();

  println!("Part One: {}", part_one(&trees));
  println!("Part Two: {}", part_two(&trees));
  Ok(())
}

#[cfg(test)]
mod tests {
  use core::str;

  use super::*;

  const SAMPLES_SQUARES_1: &str = include_str!("../samples/squares/1.txt");
  const SAMPLES_SQUARES_2: &str = include_str!("../samples/squares/2.txt");
  const SAMPLES_SQUARES_5: &str = include_str!("../samples/squares/5.txt");
  const SAMPLES_SQUARES_30: &str = include_str!("../samples/squares/30.txt");

  const SAMPLES_ROTATED_SQUARES_1: &str = include_str!("../samples/rotated_squares/1.txt");
  const SAMPLES_ROTATED_SQUARES_5: &str = include_str!("../samples/rotated_squares/5.txt");
  const SAMPLES_ROTATED_SQUARES_6: &str = include_str!("../samples/rotated_squares/6.txt");
  const SAMPLES_ROTATED_SQUARES_196: &str = include_str!("../samples/rotated_squares/196.txt");

  fn split_samples(input: &str) -> impl Iterator<Item = &[u8]> {
    input.split("\n\n").map(str::as_bytes)
  }

  #[test]
  fn square_samples() {
    for (set, square_count) in &[
      (SAMPLES_SQUARES_1, 1),
      (SAMPLES_SQUARES_2, 2),
      (SAMPLES_SQUARES_5, 5),
      (SAMPLES_SQUARES_30, 30),
    ] {
      for s in split_samples(set) {
        let trees = trees(s).collect::<HashSet<_>>();
        assert_eq!(part_one(&trees), *square_count);
      }
    }
  }

  #[test]
  fn rotated_square_samples() {
    for (set, square_count) in &[
      (SAMPLES_ROTATED_SQUARES_1, 1),
      (SAMPLES_ROTATED_SQUARES_5, 5),
      (SAMPLES_ROTATED_SQUARES_6, 6),
      (SAMPLES_ROTATED_SQUARES_196, 196),
    ] {
      for s in split_samples(set) {
        let trees = trees(s).collect::<HashSet<_>>();
        assert_eq!(part_two(&trees), *square_count);
      }
    }
  }
}
