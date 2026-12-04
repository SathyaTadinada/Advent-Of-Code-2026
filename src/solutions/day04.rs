use std::fmt::Display;

use crate::Solution;

pub struct Day;

impl Solution for Day {
    const TITLE: &str = "Perilous Pier";

    type Input = Vec<Vec<char>>;

    fn parse(data: &str) -> Self::Input {
        data.lines().map(|line| line.chars().collect()).collect()
    }

    fn part_1(input: &Self::Input) -> impl Display {
        let mut total = 0;

        for barcode in input {
            total += fewest(barcode);
        }

        total
    }

    fn part_2(input: &Self::Input) -> impl Display {
        fewest(&input.concat())
    }
}

fn fewest(barcode: &[char]) -> usize {
    for p in 1..=barcode.len() {
        let mut slots = vec!['?'; p];
        let mut ok = true;

        for (i, &c) in barcode.iter().enumerate() {
            if c == '?' {
                continue;
            }
            if slots[i % p] == '?' {
                slots[i % p] = c;
            } else if slots[i % p] != c {
                ok = false;
                break;
            }
        }

        if ok {
            return p;
        }
    }
    barcode.len()
}

#[cfg(test)]
mod tests {
    use super::Day;

    const EXAMPLE: &str = r#"
rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???
"#;

    const EXAMPLE2: &str = r#"
rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r
"#;

    #[test]
    fn part_1() {
        assert_eq!(crate::part_1::<Day>(EXAMPLE), "16");
    }

    #[test]
    fn part_2() {
        assert_eq!(crate::part_2::<Day>(EXAMPLE2), "16");
    }
}
