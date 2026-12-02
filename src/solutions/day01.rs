use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashMap},
    fmt::Display,
};

use crate::Solution;

pub struct Day;

impl Solution for Day {
    const TITLE: &str = "Dusty Shed";

    type Input = HashMap<u32, u32>;

    fn parse(data: &str) -> Self::Input {
        let mut map: HashMap<u32, u32> = HashMap::new();
        for num in data.lines().map(|n| n.parse().unwrap()) {
            *map.entry(num).or_insert(0) += 1;
        }
        map
    }

    fn part_1(input: &Self::Input) -> impl Display {
        let mut heap: BinaryHeap<(u32, u32)> = input.iter().map(|(&a, &b)| (b, a)).collect();
        heap.pop().unwrap_or((0, 0)).1
            * heap.pop().unwrap_or((0, 0)).1
            * heap.pop().unwrap_or((0, 0)).1
    }

    fn part_2(input: &Self::Input) -> impl Display {
        let mut heap: BinaryHeap<Reverse<(u32, u32)>> =
            input.iter().map(|(&a, &b)| Reverse((b, a))).collect();
        heap.pop().unwrap().0.1 * heap.pop().unwrap().0.1 * heap.pop().unwrap().0.1
    }
}

#[cfg(test)]
mod tests {
    use super::Day;

    const EXAMPLE: &str = r#"
57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76
"#;

    #[test]
    fn part_1() {
        assert_eq!(crate::part_1::<Day>(EXAMPLE), "186276");
    }

    #[test]
    fn part_2() {
        assert_eq!(crate::part_2::<Day>(EXAMPLE), "193050");
    }
}
