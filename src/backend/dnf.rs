use anyhow::Result;
use std::process::Command;

use super::traits::Backend;

pub struct DnfBackend;

impl Backend for DnfBackend {
    fn install(&self, package: &str) -> Result<()> {
        Command::new("sudo")
            .args(["dnf", "install", "-y", package])
            .status()?;

        Ok(())
    }

    fn remove(&self, package: &str) -> Result<()> {
        Command::new("sudo")
            .args(["dnf", "remove", "-y", package])
            .status()?;

        Ok(())
    }

    fn search(&self, query: &str) -> Result<()> {
        Command::new("dnf")
            .args(["search", query])
            .status()?;

        Ok(())
    }

    fn update(&self) -> Result<()> {
        Command::new("sudo")
            .args(["dnf", "update", "-y"])
            .status()?;

        Ok(())
    }
}