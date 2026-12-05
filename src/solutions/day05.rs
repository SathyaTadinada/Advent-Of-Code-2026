use std::{collections::HashSet, fmt::Display};

use crate::Solution;

pub struct Day;

impl Solution for Day {
    const TITLE: &str = "Rhythmic Factory";

    type Input = Vec<Button>;

    fn parse(data: &str) -> Self::Input {
        data.split_whitespace()
            .map(|instr| {
                let s = instr.trim_matches(['[', ']']);
                match s {
                    "oct" => Button::Oct,
                    "bksp" => Button::Bksp,
                    _ if s.starts_with('*') => Button::Mul(s[1..].parse().unwrap()),
                    _ if s.starts_with('/') => Button::Div(s[1..].parse().unwrap()),
                    _ => match s.split_once("->") {
                        Some((from, to)) => Button::Replace(from.to_string(), to.to_string()),
                        None => Button::Append(s.parse().unwrap()),
                    },
                }
            })
            .collect()
    }

    fn part_1(input: &Self::Input) -> impl Display {
        let mut seen: HashSet<u64> = HashSet::new();
        seen.insert(0);
        let mut current = vec![0];

        for _ in 0..3 {
            let mut next = Vec::new();
            for &n in &current {
                for button in input {
                    let m = press(n, button);
                    if seen.insert(m) {
                        next.push(m);
                    }
                }
            }
            current = next;
        }

        seen.iter().sum::<u64>()
    }

    fn part_2(input: &Self::Input) -> impl Display {
        let mut seen: HashSet<u64> = HashSet::new();
        seen.insert(0);
        let mut current = vec![0];

        while !current.is_empty() {
            let mut next = Vec::new();
            for &n in &current {
                for button in input {
                    let m = press(n, button);
                    if m > 9999 {
                        continue;
                    }
                    if seen.insert(m) {
                        next.push(m);
                    }
                }
            }
            current = next;
        }

        seen.iter().sum::<u64>()
    }
}

pub enum Button {
    Append(u64),
    Mul(u64),
    Div(u64),
    Replace(String, String),
    Oct,
    Bksp,
}

fn press(n: u64, button: &Button) -> u64 {
    match button {
        Button::Append(a) => {
            if n == 0 {
                *a
            } else {
                format!("{n}{a}").parse().unwrap()
            }
        }
        Button::Mul(a) => n * a,
        Button::Div(a) => n / a,
        Button::Replace(from, to) => n.to_string().replace(from, to).parse().unwrap(),
        Button::Oct => format!("{n:o}").parse().unwrap(),
        Button::Bksp => n / 10,
    }
}

#[cfg(test)]
mod tests {
    use super::Day;

    const EXAMPLE: &str = r#"
[9] [*9] [/2] [1->9] [oct] [bksp]
"#;

    #[test]
    fn part_1() {
        assert_eq!(crate::part_1::<Day>(EXAMPLE), "4268");
    }

    #[test]
    fn part_2() {
        assert_eq!(crate::part_2::<Day>(EXAMPLE), "35332647");
    }
}
