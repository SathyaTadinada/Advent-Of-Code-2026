use std::fmt::Display;

use crate::Solution;

pub struct Day;

impl Solution for Day {
    const TITLE: &str = "{title}";

    type Input = String;

    fn parse(data: &str) -> Self::Input {
        data.to_string()
    }

    fn part_1(input: &Self::Input) -> impl Display {
        0
    }

    fn part_2(input: &Self::Input) -> impl Display {
        0
    }
}

#[cfg(test)]
mod tests {
    use super::Day;

    const EXAMPLE: &str = r#"
{example}
"#;

    #[test]
    fn part_1() {
        assert_eq!(crate::part_1::<Day>(EXAMPLE), "0");
    }

    #[test]
    fn part_2() {
        assert_eq!(crate::part_2::<Day>(EXAMPLE), "0");
    }
}
