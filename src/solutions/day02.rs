use std::fmt::Display;

use crate::Solution;

pub struct Day;

impl Solution for Day {
    const TITLE: &str = "Fulminating Farmland";

    type Input = Vec<i32>;

    fn parse(data: &str) -> Self::Input {
        data.chars()
            .map(|c| "roygbv".find(c).unwrap() as i32)
            .collect()
    }

    fn part_1(input: &Self::Input) -> impl Display {
        let mut current = 0;
        let mut total = 0;
        for &target in input {
            let mut distance = (target - current).rem_euclid(6);
            if distance == 0 {
                distance = 6;
            }
            total += distance;
            current = target;
        }
        total
    }

    fn part_2(input: &Self::Input) -> impl Display {
        let mut counts = [0, 0, 0, 0, 0, 0];
        for count in input.iter() {
            counts[*count as usize] += 1;
        }

        let mut current = 0;
        let mut total = 0;

        for _i in 0..input.len() {
            for d in (1..=6).rev() {
                let target = (current + d) % 6;
                if counts[target] > 0 {
                    counts[target] -= 1;
                    total += d;
                    current = target;
                    break;
                }
            }
        }

        total
    }
}

#[cfg(test)]
mod tests {
    use super::Day;

    const EXAMPLE: &str = r#"
obbvb
"#;
    const EXAMPLE2: &str = r#"
roygbv
"#;
    const EXAMPLE3: &str = r#"
vbgyor
"#;
    const EXAMPLE4: &str = r#"
vvvvvv
"#;
    const EXAMPLE5: &str = r#"
rybryb
"#;
    const EXAMPLE6: &str = r#"
vrvbvg
"#;
    const EXAMPLE7: &str = r#"
groovyyoyo
"#;
    const EXAMPLE8: &str = r#"
roygbvroygbvroygbv
"#;

    #[test]
    fn part_1() {
        assert_eq!(crate::part_1::<Day>(EXAMPLE), "16");
        assert_eq!(crate::part_1::<Day>(EXAMPLE2), "11");
        assert_eq!(crate::part_1::<Day>(EXAMPLE3), "30");
        assert_eq!(crate::part_1::<Day>(EXAMPLE4), "35");
    }

    #[test]
    fn part_2() {
        assert_eq!(crate::part_2::<Day>(EXAMPLE5), "32");
        assert_eq!(crate::part_2::<Day>(EXAMPLE6), "33");
        assert_eq!(crate::part_2::<Day>(EXAMPLE7), "55");
        assert_eq!(crate::part_2::<Day>(EXAMPLE8), "103");
    }
}
