use std::io::Read as _;

use common::input_file;

fn palette(color: u8) -> usize {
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

const PALETTE: usize = 6;

fn steps(from: usize, to: usize) -> usize {
  ((to + (PALETTE - 1) - from) % PALETTE) + 1
}

fn part_one(input: &[u8]) -> usize {
  input
    .iter()
    .fold(0, |acc, c| acc + steps(acc % 6, palette(*c)))
}

fn part_two(input: &[u8]) -> usize {
  let palette = input.iter().fold([0usize; PALETTE], |mut acc, c| {
    acc[palette(*c)] += 1;
    acc
  });

  (1..=PALETTE)
    .rev()
    .fold(0, |acc, c| match palette[c % PALETTE] {
      0 => acc,
      n => acc + steps(acc % PALETTE, c % PALETTE) + PALETTE * (n - 1),
    })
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
