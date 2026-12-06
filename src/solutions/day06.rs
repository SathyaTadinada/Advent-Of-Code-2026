use std::{
    collections::{HashMap, HashSet, VecDeque},
    fmt::Display,
};

use crate::Solution;

pub struct Day;

impl Solution for Day {
    const TITLE: &str = "Obscured Airfield";

    type Input = HashMap<u32, HashSet<u32>>;

    fn parse(data: &str) -> Self::Input {
        let mut graph: Self::Input = HashMap::new();

        for line in data.lines() {
            let (light, rest) = line.split_once('-').unwrap();
            let light: u32 = light.parse().unwrap();

            for other in rest.split(',') {
                let other: u32 = other.parse().unwrap();
                graph.entry(light).or_default().insert(other);
                graph.entry(other).or_default().insert(light);
            }
        }

        graph
    }

    fn part_1(input: &Self::Input) -> impl Display {
        let (positions, side) = layout(input);
        let center = (side / 2, side / 2);

        for (&light, &pos) in &positions {
            if pos == center {
                return light;
            }
        }

        unreachable!()
    }

    fn part_2(input: &Self::Input) -> impl Display {
        let anchors = [(1, (47, 30)), (2, (29, 59)), (3, (56, 35))];
        let (x, y) = locate(input, &anchors, 2026);
        format!("{x},{y}")
    }
}

fn layout(graph: &HashMap<u32, HashSet<u32>>) -> (HashMap<u32, (i32, i32)>, i32) {
    let mut corners = Vec::new();
    for (&light, neighbors) in graph {
        if neighbors.len() == 2 {
            corners.push(light);
        }
    }

    let origin = corners[0];
    let from_origin = bfs(graph, origin);

    let mut next_corner = corners[1];
    for &corner in &corners[2..] {
        if from_origin[&corner] < from_origin[&next_corner] {
            next_corner = corner;
        }
    }

    let side = from_origin[&next_corner];
    let from_next = bfs(graph, next_corner);

    let mut positions = HashMap::new();
    for &light in graph.keys() {
        let col = (from_origin[&light] - from_next[&light] + side) / 2;
        let row = from_origin[&light] - col;
        positions.insert(light, (col, row));
    }

    (positions, side)
}

fn locate(
    graph: &HashMap<u32, HashSet<u32>>,
    anchors: &[(u32, (i32, i32))],
    target: u32,
) -> (i32, i32) {
    let (positions, _) = layout(graph);
    let (anchor, (anchor_x, anchor_y)) = anchors[0];
    let (anchor_col, anchor_row) = positions[&anchor];

    for orientation in 0..8 {
        let place = |light: u32| {
            let (col, row) = positions[&light];
            let (dx, dy) = turn(col - anchor_col, row - anchor_row, orientation);
            (anchor_x + dx, anchor_y + dy)
        };

        let mut fits = true;
        for &(light, xy) in anchors {
            if place(light) != xy {
                fits = false;
            }
        }

        if fits {
            return place(target);
        }
    }

    unreachable!()
}

fn turn(cols: i32, rows: i32, orientation: usize) -> (i32, i32) {
    match orientation {
        0 => (cols, rows),
        1 => (-cols, rows),
        2 => (cols, -rows),
        3 => (-cols, -rows),
        4 => (rows, cols),
        5 => (-rows, cols),
        6 => (rows, -cols),
        _ => (-rows, -cols),
    }
}

fn bfs(graph: &HashMap<u32, HashSet<u32>>, start: u32) -> HashMap<u32, i32> {
    let mut dist = HashMap::new();
    dist.insert(start, 0);
    let mut queue = VecDeque::new();
    queue.push_back(start);

    while let Some(light) = queue.pop_front() {
        for &neighbor in &graph[&light] {
            if !dist.contains_key(&neighbor) {
                dist.insert(neighbor, dist[&light] + 1);
                queue.push_back(neighbor);
            }
        }
    }

    dist
}

#[cfg(test)]
mod tests {
    use super::{Day, locate};
    use crate::Solution;

    const EXAMPLE: &str = r#"
7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3
"#;

    #[test]
    fn part_1() {
        assert_eq!(crate::part_1::<Day>(EXAMPLE), "6");
    }

    #[test]
    fn part_2() {
        let graph = Day::parse(EXAMPLE.trim());
        let anchors = [(1, (11, 20)), (2, (10, 22)), (3, (12, 20))];
        assert_eq!(locate(&graph, &anchors, 7), (12, 22));
    }
}
