use anyhow::Result;

use crate::resolver::resolver::get_backend;

pub fn run(package: &str) -> Result<()> {
    println!("Installing {}", package);

    let backend = get_backend();

    backend.install(package)?;

    Ok(())
}