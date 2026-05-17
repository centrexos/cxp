use anyhow::Result;

use crate::resolver::resolver::get_backend;

pub fn run(package: &str) -> Result<()> {
    println!("Removing {}", package);

    let backend = get_backend();

    backend.remove(package)?;

    Ok(())
}