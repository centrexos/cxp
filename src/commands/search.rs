use anyhow::Result;

use crate::resolver::resolver::get_backend;

pub fn run(query: &str) -> Result<()> {
    let backend = get_backend();

    backend.search(query)?;

    Ok(())
}