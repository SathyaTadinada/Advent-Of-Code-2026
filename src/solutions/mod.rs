pub mod day01;

use crate::{Runner, run};

pub const DAYS: &[(u8, Runner)] = &[
    (1, run::<day01::Day>),
];
