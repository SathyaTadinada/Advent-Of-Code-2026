pub mod day01;
pub mod day02;
pub mod day03;
pub mod day04;

use crate::{Runner, run};

pub const DAYS: &[(u8, Runner)] = &[
    (1, run::<day01::Day>),
    (2, run::<day02::Day>),
    (3, run::<day03::Day>),
    (4, run::<day04::Day>),
];
