use std::fmt::Display;

use crate::Solution;

pub struct Day;

impl Solution for Day {
    const TITLE: &str = "Word Pass";

    type Input = (Vec<u8>, usize, usize);

    fn parse(data: &str) -> Self::Input {
        let values: Vec<&str> = data
            .lines()
            .map(|line| line.split_once(": ").unwrap().1)
            .collect();
        (
            values[0].as_bytes().to_vec(),
            values[1].parse().unwrap(),
            values[2].parse().unwrap(),
        )
    }

    fn part_1(input: &Self::Input) -> impl Display {
        let (seed, start, length) = input;
        password(seed, start - 1, *length)
    }

    fn part_2(input: &Self::Input) -> impl Display {
        let (seed, start, length) = input;
        password(seed, start - 1 + 100_000_000_000_000, *length)
    }
}

fn password(seed: &[u8], first: usize, length: usize) -> String {
    let mut password = String::new();
    for i in 0..length {
        password.push(letter_at(seed, first + i) as char);
    }
    password
}

fn letter_at(seed: &[u8], mut index: usize) -> u8 {
    while index >= seed.len() {
        let past_seed = index - seed.len();
        let step = ((8 * past_seed + 1).isqrt() - 1) / 2 + 1; // gauss sum, n(n+1)/2 (thanks brayden)
        let step_start = seed.len() + step * (step - 1) / 2;
        let offset = index - step_start;
        let copy_start = step - 1;
        let copy_end = copy_start + step - 1;
        index = copy_end - offset;
    }
    seed[index]
}

#[cfg(test)]
mod tests {
    use super::Day;

    const EXAMPLE: &str = r#"
Seed: abcde
Password start: 60
Password length: 8
"#;

    #[test]
    fn part_1() {
        assert_eq!(crate::part_1::<Day>(EXAMPLE), "dceacbed");
    }

    #[test]
    fn part_2() {
        assert_eq!(crate::part_2::<Day>(EXAMPLE), "edebcaac");
    }
}
