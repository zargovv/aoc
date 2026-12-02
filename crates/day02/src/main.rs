use std::{cmp::Reverse, io::Read as _};

use common::input_file;

fn color_idx(color: u8) -> usize {
  match color {
    b'r' => 0,
    b'o' => 1,
    b'y' => 2,
    b'g' => 3,
    b'b' => 4,
    b'v' => 5,
    _ => unreachable!(),
  }
}

fn preprocess_input() -> std::io::Result<Vec<u8>> {
  let mut buf = Vec::new();
  input_file!().open()?.read_to_end(&mut buf)?;
  buf.truncate(buf.trim_ascii_end().len());
  Ok(buf)
}

fn part_one(input: &[u8]) -> usize {
  let mut pos = 0;
  for c in input {
    let idx = color_idx(*c);
    pos += ((idx + 5 - (pos % 6)) % 6) + 1;
  }
  pos
}

fn part_two(input: &[u8]) -> usize {
  let mut input = input.to_owned();
  input.sort_unstable_by_key(|b| Reverse(((color_idx(*b) + 5) % 6) + 1));
  part_one(&input)
}

fn main() -> std::io::Result<()> {
  let input = preprocess_input()?;
  println!("Part One: {}", part_one(&input));
  println!("Part Two: {}", part_two(&input));
  Ok(())
}

#[cfg(test)]
mod tests {
  use crate::*;

  #[test]
  fn part_one_samples() {
    assert_eq!(part_one(b"obbvb"), 16);
    assert_eq!(part_one(b"roygbv"), 11);
    assert_eq!(part_one(b"vbgyor"), 30);
    assert_eq!(part_one(b"vvvvvv"), 35);
  }

  #[test]
  fn part_two_samples() {
    assert_eq!(part_two(b"vrvbvg"), 33);
    assert_eq!(part_two(b"groovyyoyo"), 55);
    assert_eq!(part_two(b"roygbvroygbvroygbv"), 103);
  }
}
