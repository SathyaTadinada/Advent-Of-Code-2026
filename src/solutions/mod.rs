pub mod day01;
pub mod day02;
pub mod day03;
pub mod day04;
pub mod day05;
pub mod day06;
pub mod day07;
pub mod day08;

use crate::{Runner, run};

pub const DAYS: &[(u8, Runner)] = &[
    (1, run::<day01::Day>),
    (2, run::<day02::Day>),
    (3, run::<day03::Day>),
    (4, run::<day04::Day>),
    (5, run::<day05::Day>),
    (6, run::<day06::Day>),
    (7, run::<day07::Day>),
    (8, run::<day08::Day>),
];
