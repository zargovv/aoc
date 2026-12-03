use core::ops::{Add, Sub};
use std::{collections::BTreeSet, io::Read};

use common::input_file;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct Vec2 {
  x: usize,
  y: usize,
}

impl Vec2 {
  const ZERO: Self = Self::new(0, 0);
  const fn new(x: usize, y: usize) -> Self {
    Self { x, y }
  }
}

impl TryFrom<IVec2> for Vec2 {
  type Error = std::num::TryFromIntError;
  fn try_from(v: IVec2) -> Result<Self, Self::Error> {
    Ok(Vec2::new(v.x.try_into()?, v.y.try_into()?))
  }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct IVec2 {
  x: isize,
  y: isize,
}

impl IVec2 {
  /// The vector rotated by 90deg.
  const fn perp(self) -> Self {
    Self {
      x: -self.y,
      y: self.x,
    }
  }
}

impl Add for IVec2 {
  type Output = Self;
  fn add(self, rhs: Self) -> Self {
    Self {
      x: self.x + rhs.x,
      y: self.y + rhs.y,
    }
  }
}

impl Sub for IVec2 {
  type Output = Self;
  fn sub(self, rhs: Self) -> Self {
    Self {
      x: self.x - rhs.x,
      y: self.y - rhs.y,
    }
  }
}

impl From<Vec2> for IVec2 {
  fn from(v: Vec2) -> Self {
    Self {
      x: v.x.cast_signed(),
      y: v.y.cast_signed(),
    }
  }
}

/// Collects trees into a set of positions.
fn collect_trees(input: &[u8]) -> BTreeSet<Vec2> {
  let mut pos = Vec2::ZERO;
  let mut set = BTreeSet::new();

  for b in input {
    match b {
      b'\r' => {}
      b'\n' => {
        pos.x = 0;
        pos.y += 1;
      }
      b @ (b'.' | b'#') => {
        if *b == b'#' {
          set.insert(pos);
        }
        pos.x += 1;
      }
      _ => unreachable!(),
    }
  }
  set
}

#[derive(Debug, Clone, Copy)]
struct DoubleAnchorSquare<'a> {
  trees: &'a BTreeSet<Vec2>,
  p0: Vec2,
  p1: Vec2,
}

impl<'a> DoubleAnchorSquare<'a> {
  fn double_point_combinations(trees: &'a BTreeSet<Vec2>) -> Box<dyn Iterator<Item = Self> + 'a> {
    Box::new(trees.iter().copied().flat_map(move |p0| {
      trees
        .iter()
        .filter(move |p1| p1.x > p0.x)
        .copied()
        .map(move |p1| DoubleAnchorSquare { trees, p0, p1 })
    }))
  }

  fn exists(&self) -> bool {
    let a = IVec2::from(self.p0);
    let b = IVec2::from(self.p1);
    let edge = b - a;

    edge.x > 0
      && edge.y >= 0
      && Vec2::try_from(b + edge.perp()).is_ok_and(|p| self.trees.contains(&p))
      && Vec2::try_from(a + edge.perp()).is_ok_and(|p| self.trees.contains(&p))
  }
}

fn part_one(trees: &BTreeSet<Vec2>) -> usize {
  DoubleAnchorSquare::double_point_combinations(trees)
    .filter(|d| d.p0.y == d.p1.y)
    .filter(DoubleAnchorSquare::exists)
    .count()
}

fn part_two(trees: &BTreeSet<Vec2>) -> usize {
  DoubleAnchorSquare::double_point_combinations(trees)
    .filter(DoubleAnchorSquare::exists)
    .count()
}

fn main() -> std::io::Result<()> {
  let mut buf = Vec::new();
  input_file!().open()?.read_to_end(&mut buf)?;

  let trees = collect_trees(&buf);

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

  fn split_samples(input: &str) -> str::Split<'_, &str> {
    input.split("\n\n")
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
        let trees = collect_trees(s.as_bytes());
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
        let trees = collect_trees(s.as_bytes());
        println!("{s}\n");
        assert_eq!(part_two(&trees), *square_count);
      }
    }
  }
}
