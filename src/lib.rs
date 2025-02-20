pub mod config;
pub mod health;
pub mod monitor;

pub use config::Config;

#[derive(Debug, Clone)]
pub struct HealthMonitor {
    config: Config,
}

impl HealthMonitor {
    pub fn new(config: Config) -> Self {
        Self { config }
    }

    pub fn from_config_file<P: AsRef<std::path::Path>>(path: P) -> Result<Self, Box<dyn std::error::Error>> {
        let config = Config::from_file(path)?;
        Ok(Self::new(config))
    }

    pub fn config(&self) -> &Config {
        &self.config
    }

    pub fn environments(&self) -> Vec<&str> {
        self.config.list_environments()
    }
}