use std::{collections::HashSet, fmt::Display};

use crate::Solution;

pub struct Day;

impl Solution for Day {
    const TITLE: &str = "Foggy Forest";

    type Input = Vec<Vec<bool>>;

    fn parse(data: &str) -> Self::Input {
        data.lines()
            .map(|line| line.chars().map(|c| c == '#').collect())
            .collect()
    }

    fn part_1(input: &Self::Input) -> impl Display {
        let height = input.len();
        let width = input[0].len();
        let mut count = 0;

        for y in 0..height {
            for x in 0..width {
                if !input[y][x] {
                    continue;
                }

                let mut k = 1;
                while x + k < width && y + k < height {
                    if input[y + k][x + k] && input[y][x + k] && input[y + k][x] {
                        count += 1;
                    }
                    k += 1;
                }
            }
        }

        count
    }

    fn part_2(input: &Self::Input) -> impl Display {
        let mut trees = HashSet::new();
        for (y, row) in input.iter().enumerate() {
            for (x, &cell) in row.iter().enumerate() {
                if cell {
                    trees.insert((x as i32, y as i32));
                }
            }
        }

        let mut count = 0;
        for &(px, py) in &trees {
            for &(qx, qy) in &trees {
                let a = qx - px;
                let b = qy - py;
                if a > 0
                    && b >= 0
                    && trees.contains(&(px - b, py + a))
                    && trees.contains(&(qx - b, qy + a))
                {
                    count += 1;
                }
            }
        }

        count
    }
}

#[cfg(test)]
mod tests {
    use super::Day;

    const EXAMPLE: &str = r#"
#...#
.....
.....
.....
#...#
"#;
    const EXAMPLE2: &str = r#"
.#..#
.....
.....
.#..#
.....
"#;
    const EXAMPLE3: &str = r#"
.....
.....
.##..
.##..
.....
"#;
    const EXAMPLE4: &str = r#"
#.###
.##.#
##.##
.#.#.
.##.#
"#;
    const EXAMPLE5: &str = r#"
#..#
.##.
.##.
#..#
"#;
    const EXAMPLE6: &str = r#"
#...#
.....
..#.#
.....
#.#.#
"#;
    const EXAMPLE7: &str = r#"
#...#..
.......
..#...#
.......
#...#..
.......
..#...#
"#;
    const EXAMPLE8: &str = r#"
.##..
.##.#
.....
#.##.
..##.
"#;
    const EXAMPLE9: &str = r#"
#.#.#
.....
#.#.#
.....
#.#.#
"#;
    const EXAMPLE10: &str = r#"
#####
#####
#####
#####
#####
"#;

    const EXAMPLE11: &str = r#"
#...#
.....
.....
.....
#...#
"#;
    const EXAMPLE12: &str = r#"
.#...
....#
.....
#....
...#.
"#;
    const EXAMPLE13: &str = r#"
..#..
.....
#...#
.....
..#..
"#;
    const EXAMPLE14: &str = r#"
....#..
.......
#......
.......
......#
.......
..#....
"#;
    const EXAMPLE15: &str = r#"
#..#..#
.......
.......
#..#..#
.......
.......
#..#..#
"#;
    const EXAMPLE16: &str = r#"
..#....
....#..
.#....#
...#...
#....#.
..#....
....#..
"#;
    const EXAMPLE17: &str = r#"
#.###
.##.#
##.##
.#.#.
.##.#
"#;
    const EXAMPLE18: &str = r#"
#######
#######
#######
#######
#######
#######
#######
"#;

    #[test]
    fn part_1() {
        assert_eq!(crate::part_1::<Day>(EXAMPLE), "1");
        assert_eq!(crate::part_1::<Day>(EXAMPLE2), "1");
        assert_eq!(crate::part_1::<Day>(EXAMPLE3), "1");
        assert_eq!(crate::part_1::<Day>(EXAMPLE4), "1");
        assert_eq!(crate::part_1::<Day>(EXAMPLE5), "2");
        assert_eq!(crate::part_1::<Day>(EXAMPLE6), "2");
        assert_eq!(crate::part_1::<Day>(EXAMPLE7), "2");
        assert_eq!(crate::part_1::<Day>(EXAMPLE8), "2");
        assert_eq!(crate::part_1::<Day>(EXAMPLE9), "5");
        assert_eq!(crate::part_1::<Day>(EXAMPLE10), "30");
    }

    #[test]
    fn part_2() {
        assert_eq!(crate::part_2::<Day>(EXAMPLE11), "1");
        assert_eq!(crate::part_2::<Day>(EXAMPLE12), "1");
        assert_eq!(crate::part_2::<Day>(EXAMPLE13), "1");
        assert_eq!(crate::part_2::<Day>(EXAMPLE14), "1");
        assert_eq!(crate::part_2::<Day>(EXAMPLE15), "6");
        assert_eq!(crate::part_2::<Day>(EXAMPLE16), "6");
        assert_eq!(crate::part_2::<Day>(EXAMPLE17), "5");
        assert_eq!(crate::part_2::<Day>(EXAMPLE18), "196");
    }
}
