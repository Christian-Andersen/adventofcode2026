use anyhow::Result;

pub mod days;

fn main() -> Result<()> {
    for run in days::ALL {
        run()?;
    }
    Ok(())
}
