#[cfg(test)]
mod tests {
    use std::collections::HashMap;
    use std::fs;

    use anyhow::{Result, bail};

    fn check(actual: u32, expected: u32) -> Result<()> {
        if actual != expected {
            bail!("expected {expected}, got {actual}");
        }
        Ok(())
    }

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

    #[test]
    fn one_example() -> Result<()> {
        check(one("../inputs/day01/examples/01.txt")?, 186_276)
    }

    #[test]
    fn one_real() -> Result<()> {
        check(one("../inputs/day01/real.txt")?, 128_108_430)
    }

    #[test]
    fn two_example() -> Result<()> {
        check(two("../inputs/day01/examples/01.txt")?, 193_050)
    }

    #[test]
    fn two_real() -> Result<()> {
        check(two("../inputs/day01/real.txt")?, 511_511_116)
    }
}
