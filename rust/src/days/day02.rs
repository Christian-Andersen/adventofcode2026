use std::fs;

use anyhow::{Result, bail};

const COLORS: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];
const COLOR_ORDER: [char; 6] = ['r', 'v', 'b', 'g', 'y', 'o'];

fn one(s: &str) -> Result<usize> {
    let raw_input = fs::read_to_string(s)?;
    let input = raw_input.trim_end();
    let mut cursor = 0;
    for letter in input.chars() {
        loop {
            cursor += 1;
            #[expect(clippy::indexing_slicing, reason = "index is modulo COLORS.len()")]
            if letter == COLORS[cursor % COLORS.len()] {
                break;
            }
        }
    }
    Ok(cursor)
}

fn two(s: &str) -> Result<usize> {
    let raw_input = fs::read_to_string(s)?;
    let input = raw_input.trim_end();
    let mut cursor = 0;
    for letter in COLOR_ORDER {
        let count = input.matches(letter).count();
        for _ in 0..count {
            loop {
                cursor += 1;
                #[expect(clippy::indexing_slicing, reason = "index is modulo COLORS.len()")]
                if letter == COLORS[cursor % COLORS.len()] {
                    break;
                }
            }
        }
    }
    Ok(cursor)
}

pub(super) fn run() -> Result<()> {
    let actual = one("../inputs/day02_example.txt")?;
    let expected = 23;
    if actual != expected {
        bail!("expected {expected}, got {actual}");
    }
    let actual = one("../inputs/day02.txt")?;
    println!("{actual}");
    let actual = two("../inputs/day02_example.txt")?;
    let expected = 103;
    if actual != expected {
        bail!("expected {expected}, got {actual}");
    }
    let actual = two("../inputs/day02.txt")?;
    println!("{actual}");
    Ok(())
}
