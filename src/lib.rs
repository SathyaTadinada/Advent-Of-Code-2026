pub mod solutions;

use std::fmt::Display;

pub type Runner = fn(u8, &str, Option<u8>);

pub trait Solution {
    const TITLE: &str;

    type Input;

    fn parse(data: &str) -> Self::Input;
    fn part_1(input: &Self::Input) -> impl Display;
    fn part_2(input: &Self::Input) -> impl Display;
}

pub fn run<S: Solution>(day: u8, data: &str, part: Option<u8>) {
    println!("--- Day {day}: {} ---", S::TITLE);
    let input = S::parse(data);

    if part != Some(2) {
        println!("Part 1: {}", S::part_1(&input));
    }
    if part != Some(1) {
        println!("Part 2: {}", S::part_2(&input));
    }
}

pub fn part_1<S: Solution>(data: &str) -> String {
    S::part_1(&S::parse(data.trim_matches('\n'))).to_string()
}

pub fn part_2<S: Solution>(data: &str) -> String {
    S::part_2(&S::parse(data.trim_matches('\n'))).to_string()
}
