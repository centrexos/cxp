use anyhow::Result;
use std::process::Command;

use super::traits::Backend;

pub struct AptBackend;

impl Backend for AptBackend {
    fn install(&self, package: &str) -> Result<()> {
        Command::new("sudo")
            .args(["apt", "install", "-y", package])
            .status()?;

        Ok(())
    }

    fn remove(&self, package: &str) -> Result<()> {
        Command::new("sudo")
            .args(["apt", "remove", "-y", package])
            .status()?;

        Ok(())
    }

    fn search(&self, query: &str) -> Result<()> {
        Command::new("apt")
            .args(["search", query])
            .status()?;

        Ok(())
    }

    fn update(&self) -> Result<()> {
        Command::new("sudo")
            .args(["apt", "update"])
            .status()?;

        Ok(())
    }
}