use anyhow::Result;

use crate::resolver::resolver::get_backend;

pub fn run() -> Result<()> {
    let backend = get_backend();

    backend.update()?;

    Ok(())
}