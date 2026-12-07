use std::{collections::HashMap, fmt::Display};

use crate::Solution;

pub struct Day;

impl Solution for Day {
    const TITLE: &str = "Lava Flows";

    type Input = Vec<(String, Rule)>;

    fn parse(data: &str) -> Self::Input {
        let mut rules = Vec::new();
        for line in data.lines() {
            let words: Vec<&str> = line.split_whitespace().collect();
            let name = words[0].to_string();
            let rule = match words[2] {
                "at" => {
                    let (x, y) = words[3].split_once(',').unwrap();
                    Rule::At([x.parse().unwrap(), y.parse().unwrap()])
                }
                "between" => Rule::Between(words[3].to_string(), words[5].to_string()),
                offset => {
                    let (dx, dy) = offset.split_once(',').unwrap();
                    Rule::From(
                        [dx.parse().unwrap(), dy.parse().unwrap()],
                        words[4].to_string(),
                    )
                }
            };
            rules.push((name, rule));
        }
        rules
    }

    fn part_1(input: &Self::Input) -> impl Display {
        let (x, y) = solve(input, "SHOVEL");
        format!("{x},{y}")
    }

    fn part_2(input: &Self::Input) -> impl Display {
        let (x, y) = solve(input, "X");
        format!("{x},{y}")
    }
}

pub enum Rule {
    At([f64; 2]),
    From([f64; 2], String),
    Between(String, String),
}

fn solve(rules: &[(String, Rule)], target: &str) -> (i64, i64) {
    let mut columns: HashMap<&str, usize> = HashMap::new();
    for (name, rule) in rules {
        let mut names = vec![name.as_str()];
        match rule {
            Rule::At(_) => {}
            Rule::From(_, base) => names.push(base),
            Rule::Between(first, second) => {
                names.push(first);
                names.push(second);
            }
        }
        for name in names {
            if !columns.contains_key(name) {
                let next = columns.len();
                columns.insert(name, next);
            }
        }
    }

    let name_count = columns.len();
    let mut rows: Vec<Vec<f64>> = Vec::new();
    for (name, rule) in rules {
        let mut row = vec![0.0; name_count + 2];
        row[columns[name.as_str()]] += 1.0;
        match rule {
            Rule::At(pos) => {
                row[name_count] = pos[0];
                row[name_count + 1] = pos[1];
            }
            Rule::From(offset, base) => {
                row[columns[base.as_str()]] -= 1.0;
                row[name_count] = offset[0];
                row[name_count + 1] = offset[1];
            }
            Rule::Between(first, second) => {
                row[columns[first.as_str()]] -= 0.5;
                row[columns[second.as_str()]] -= 0.5;
            }
        }
        rows.push(row);
    }

    let mut next_row = 0;
    for col in 0..name_count {
        let mut found = next_row;
        while found < rows.len() && rows[found][col] == 0.0 {
            found += 1;
        }
        if found == rows.len() {
            continue;
        }

        rows.swap(next_row, found);
        let pivot_row = rows[next_row].clone();

        for (r, row) in rows.iter_mut().enumerate() {
            let factor = row[col] / pivot_row[col];
            if r != next_row && factor != 0.0 {
                for c in 0..name_count + 2 {
                    row[c] -= factor * pivot_row[c];
                }
            }
        }
        next_row += 1;
    }

    let target_col = columns[target];
    for row in &rows {
        if row[target_col] != 0.0 {
            let x = row[name_count] / row[target_col];
            let y = row[name_count + 1] / row[target_col];
            return (x.round() as i64, y.round() as i64);
        }
    }
    unreachable!()
}

#[cfg(test)]
mod tests {
    use super::Day;

    const EXAMPLE: &str = r#"
A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B
"#;

    #[test]
    fn part_1() {
        assert_eq!(crate::part_1::<Day>(EXAMPLE), "10185,13797");
    }
}
