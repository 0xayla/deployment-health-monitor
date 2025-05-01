use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::Path;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub environments: HashMap<String, Environment>,
    pub global: GlobalConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Environment {
    pub name: String,
    pub endpoint: String,
    pub health_check_path: String,
    pub deployment_service: Option<String>,
    pub thresholds: MetricThresholds,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GlobalConfig {
    pub check_interval_seconds: u64,
    pub alert_cooldown_minutes: u64,
    pub max_retries: u32,
    pub timeout_seconds: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MetricThresholds {
    pub response_time_ms: u64,
    pub error_rate_percent: f64,
    pub cpu_usage_percent: f64,
    pub memory_usage_percent: f64,
}

#[derive(Debug, thiserror::Error)]
pub enum ConfigError {
    #[error("Failed to read config file: {0}")]
    FileRead(#[from] std::io::Error),
    #[error("Failed to parse config: {0}")]
    Parse(#[from] toml::de::Error),
    #[error("Invalid environment configuration: {env}")]
    InvalidEnvironment { env: String },
    #[error("Missing required field: {field}")]
    MissingField { field: String },
}

impl Config {
    pub fn from_file<P: AsRef<Path>>(path: P) -> Result<Self, ConfigError> {
        let content = fs::read_to_string(path)?;
        let mut config: Config = toml::from_str(&content)?;
        
        // Validate configuration
        config.validate()?;
        
        Ok(config)
    }
    
    pub fn validate(&self) -> Result<(), ConfigError> {
        // Validate global config
        if self.global.check_interval_seconds == 0 {
            return Err(ConfigError::MissingField {
                field: "global.check_interval_seconds must be > 0".to_string(),
            });
        }
        
        // Validate environments
        for (key, env) in &self.environments {
            if env.name.is_empty() {
                return Err(ConfigError::InvalidEnvironment {
                    env: format!("{}: name cannot be empty", key),
                });
            }
            
            if env.endpoint.is_empty() {
                return Err(ConfigError::InvalidEnvironment {
                    env: format!("{}: endpoint cannot be empty", key),
                });
            }
            
            // Validate URL format
            if !env.endpoint.starts_with("http://") && !env.endpoint.starts_with("https://") {
                return Err(ConfigError::InvalidEnvironment {
                    env: format!("{}: endpoint must start with http:// or https://", key),
                });
            }
            
            // Validate thresholds
            if env.thresholds.error_rate_percent < 0.0 || env.thresholds.error_rate_percent > 100.0 {
                return Err(ConfigError::InvalidEnvironment {
                    env: format!("{}: error_rate_percent must be between 0 and 100", key),
                });
            }
        }
        
        Ok(())
    }
    
    pub fn get_environment(&self, name: &str) -> Option<&Environment> {
        self.environments.get(name)
    }
}

impl Default for Config {
    fn default() -> Self {
        let mut environments = HashMap::new();
        
        environments.insert(
            "production".to_string(),
            Environment {
                name: "Production".to_string(),
                endpoint: "https://api.example.com".to_string(),
                health_check_path: "/health".to_string(),
                deployment_service: Some("kubernetes".to_string()),
                thresholds: MetricThresholds {
                    response_time_ms: 500,
                    error_rate_percent: 1.0,
                    cpu_usage_percent: 80.0,
                    memory_usage_percent: 85.0,
                },
            },
        );
        
        Self {
            environments,
            global: GlobalConfig {
                check_interval_seconds: 30,
                alert_cooldown_minutes: 5,
                max_retries: 3,
                timeout_seconds: 10,
            },
        }
    }
}