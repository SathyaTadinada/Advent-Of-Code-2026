pub mod day01;
pub mod day02;

use crate::{Runner, run};

pub const DAYS: &[(u8, Runner)] = &[
    (1, run::<day01::Day>),
    (2, run::<day02::Day>),
];
