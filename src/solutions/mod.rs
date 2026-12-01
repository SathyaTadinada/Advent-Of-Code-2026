pub mod day01;

use crate::run;

pub const DAYS: &[(u8, fn(u8, &str, Option<u8>))] = &[
    (1, run::<day01::Day>),
];
