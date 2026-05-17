use anyhow::Result;

pub trait Backend {
    fn install(&self, package: &str) -> Result<()>;
    fn remove(&self, package: &str) -> Result<()>;
    fn search(&self, query: &str) -> Result<()>;
    fn update(&self) -> Result<()>;
}