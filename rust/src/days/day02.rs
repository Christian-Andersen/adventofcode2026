#[cfg(test)]
mod tests {
    use std::fs;

    use anyhow::{Result, bail};

    fn check(actual: usize, expected: usize) -> Result<()> {
        if actual != expected {
            bail!("expected {expected}, got {actual}");
        }
        Ok(())
    }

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

    #[test]
    fn one_example_01() -> Result<()> {
        check(one("../inputs/day02/examples/01.txt")?, 23)
    }

    #[test]
    fn one_example_02() -> Result<()> {
        check(one("../inputs/day02/examples/02.txt")?, 11)
    }

    #[test]
    fn one_example_03() -> Result<()> {
        check(one("../inputs/day02/examples/03.txt")?, 30)
    }

    #[test]
    fn one_example_04() -> Result<()> {
        check(one("../inputs/day02/examples/04.txt")?, 35)
    }

    #[test]
    fn two_example_01() -> Result<()> {
        check(two("../inputs/day02/examples/01.txt")?, 103)
    }

    #[test]
    fn two_example_05() -> Result<()> {
        check(two("../inputs/day02/examples/05.txt")?, 33)
    }

    #[test]
    fn two_example_06() -> Result<()> {
        check(two("../inputs/day02/examples/06.txt")?, 55)
    }

    #[test]
    fn one_real() -> Result<()> {
        check(one("../inputs/day02/real.txt")?, 3368)
    }

    #[test]
    fn two_real() -> Result<()> {
        check(two("../inputs/day02/real.txt")?, 5629)
    }
}
