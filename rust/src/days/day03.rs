#[cfg(test)]
mod tests {
    use std::cmp;
    use std::fs;

    use anyhow::{Result, bail};

    fn check(actual: usize, expected: usize) -> Result<()> {
        if actual != expected {
            bail!("expected {expected}, got {actual}");
        }
        Ok(())
    }

    fn one(s: &str) -> Result<usize> {
        let input = fs::read_to_string(s)?;
        let rows = input.matches('\n').count();
        let Some(cols) = input.find('\n') else {
            bail!("missing newline")
        };
        if rows != cols {
            bail!("expected {rows} = {cols}");
        }
        let mut matrix = vec![vec![false; cols]; rows];
        let mut row = 0;
        let mut col = 0;
        for c in input.chars() {
            if c == '\n' {
                row += 1;
                col = 0;
                continue;
            } else if c == '#' {
                matrix[row][col] = true;
            }
            col += 1;
        }
        let mut result = 0;
        for c in 1..rows {
            for d in 1..cols {
                if !matrix[c][d] {
                    continue;
                }
                for length in 1..=cmp::min(c, d) {
                    let a = c - length;
                    let b = d - length;
                    if matrix[a][d] && matrix[a][b] && matrix[c][b] {
                        result += 1;
                        // println!("{a}, {b}, {c}, {d}");
                    }
                }
            }
        }
        Ok(result)
    }

    #[test]
    fn one_example_01() -> Result<()> {
        check(one("../inputs/day03/examples/01.txt")?, 30)
    }

    #[test]
    fn one_example_02() -> Result<()> {
        check(one("../inputs/day03/examples/02.txt")?, 1)
    }

    #[test]
    fn one_example_03() -> Result<()> {
        check(one("../inputs/day03/examples/03.txt")?, 1)
    }

    #[test]
    fn one_example_04() -> Result<()> {
        check(one("../inputs/day03/examples/04.txt")?, 1)
    }

    #[test]
    fn one_example_05() -> Result<()> {
        check(one("../inputs/day03/examples/05.txt")?, 1)
    }

    #[test]
    fn one_example_06() -> Result<()> {
        check(one("../inputs/day03/examples/06.txt")?, 2)
    }

    #[test]
    fn one_example_07() -> Result<()> {
        check(one("../inputs/day03/examples/07.txt")?, 2)
    }

    #[test]
    fn one_example_08() -> Result<()> {
        check(one("../inputs/day03/examples/08.txt")?, 2)
    }

    #[test]
    fn one_example_09() -> Result<()> {
        check(one("../inputs/day03/examples/09.txt")?, 2)
    }

    #[test]
    fn one_example_10() -> Result<()> {
        check(one("../inputs/day03/examples/10.txt")?, 5)
    }

    #[test]
    fn one_real() -> Result<()> {
        check(one("../inputs/day03/real.txt")?, 292)
    }
}

// fn two(s: &str) -> Result<usize> {
//     let raw_input = fs::read_to_string(s)?;
//     let input = raw_input.trim_end();
//     let mut cursor = 0;
//     for letter in COLOR_ORDER {
//         let count = input.matches(letter).count();
//         for _ in 0..count {
//             loop {
//                 cursor += 1;
//                 #[expect(clippy::indexing_slicing, reason = "index is modulo COLORS.len()")]
//                 if letter == COLORS[cursor % COLORS.len()] {
//                     break;
//                 }
//             }
//         }
//     }
//     Ok(cursor)
// }
