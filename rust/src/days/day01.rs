use std::collections::HashMap;
use std::fs;

use anyhow::{Result, bail};

fn one(s: &str) -> Result<u32> {
    let input = fs::read_to_string(s)?;
    let mut hm: HashMap<&str, u32> = HashMap::new();
    for line in input.lines() {
        let count = hm.entry(line).or_insert(0);
        *count += 1;
    }
    let mut entries: Vec<_> = hm.iter().collect();
    entries.sort_by(|a, b| b.1.cmp(a.1));
    let mut result = 1;
    for (key, _value) in entries.iter().take(3) {
        result *= key.parse::<u32>()?;
    }
    Ok(result)
}

fn two(s: &str) -> Result<u32> {
    let input = fs::read_to_string(s)?;
    let mut hm: HashMap<&str, u32> = HashMap::new();
    for line in input.lines() {
        let count = hm.entry(line).or_insert(0);
        *count += 1;
    }
    let mut entries: Vec<_> = hm.iter().collect();
    entries.sort_by(|a, b| a.1.cmp(b.1));
    let mut result = 1;
    for (key, _value) in entries.iter().take(3) {
        result *= key.parse::<u32>()?;
    }
    Ok(result)
}

pub(super) fn run() -> Result<()> {
    let actual = one("../inputs/day01_example.txt")?;
    let expected = 186_276;
    if actual != expected {
        bail!("expected {expected}, got {actual}");
    }
    let actual = one("../inputs/day01.txt")?;
    println!("{actual}");
    let actual = two("../inputs/day01_example.txt")?;
    let expected = 193_050;
    if actual != expected {
        bail!("expected {expected}, got {actual}");
    }
    let actual = two("../inputs/day01.txt")?;
    println!("{actual}");
    Ok(())
}
