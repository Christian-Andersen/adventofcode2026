use anyhow::Result;

pub mod day01;
pub mod day02;
pub mod day03;

pub const ALL: &[fn() -> Result<()>] = &[day01::run, day02::run, day03::run];
