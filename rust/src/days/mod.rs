use anyhow::Result;

pub mod day01;

pub const ALL: &[fn() -> Result<()>] = &[day01::run];
