use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::Path;
use thiserror::Error;

#[derive(Error, Debug)]
pub enum ConfigError {
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
    #[error("YAML parsing error: {0}")]
    Yaml(#[from] serde_yaml::Error),
    #[error("Validation error: {0}")]
    Validation(String),
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct Config {
    pub environments: HashMap<String, Environment>,
    pub alerts: AlertConfig,
    pub monitoring: MonitoringConfig,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct Environment {
    pub name: String,
    pub endpoints: Vec<Endpoint>,
    pub deployment_tool: String,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct Endpoint {
    pub name: String,
    pub url: String,
    pub health_path: String,
    pub timeout_seconds: u64,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct AlertConfig {
    pub enabled: bool,
    pub webhook_url: Option<String>,
    pub email: Option<String>,
    pub thresholds: ThresholdConfig,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct ThresholdConfig {
    pub response_time_ms: u64,
    pub error_rate_percent: f64,
    pub consecutive_failures: u32,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct MonitoringConfig {
    pub interval_seconds: u64,
    pub retry_attempts: u32,
    pub timeout_seconds: u64,
}

impl Config {
    pub fn from_file<P: AsRef<Path>>(path: P) -> Result<Self, ConfigError> {
        let content = fs::read_to_string(path)?;
        let mut config: Config = serde_yaml::from_str(&content)?;
        config.validate()?;
        Ok(config)
    }

    pub fn validate(&self) -> Result<(), ConfigError> {
        if self.environments.is_empty() {
            return Err(ConfigError::Validation(
                "At least one environment must be configured".to_string(),
            ));
        }

        for (env_name, env) in &self.environments {
            if env.endpoints.is_empty() {
                return Err(ConfigError::Validation(
                    format!("Environment '{}' must have at least one endpoint", env_name),
                ));
            }

            for endpoint in &env.endpoints {
                if endpoint.url.is_empty() {
                    return Err(ConfigError::Validation(
                        format!("Endpoint '{}' must have a valid URL", endpoint.name),
                    ));
                }

                if endpoint.timeout_seconds == 0 {
                    return Err(ConfigError::Validation(
                        format!("Endpoint '{}' timeout must be greater than 0", endpoint.name),
                    ));
                }
            }
        }

        if self.monitoring.interval_seconds == 0 {
            return Err(ConfigError::Validation(
                "Monitoring interval must be greater than 0".to_string(),
            ));
        }

        if self.alerts.thresholds.error_rate_percent < 0.0 || self.alerts.thresholds.error_rate_percent > 100.0 {
            return Err(ConfigError::Validation(
                "Error rate threshold must be between 0 and 100".to_string(),
            ));
        }

        Ok(())
    }
}

impl Default for Config {
    fn default() -> Self {
        let mut environments = HashMap::new();
        environments.insert(
            "development".to_string(),
            Environment {
                name: "development".to_string(),
                endpoints: vec![Endpoint {
                    name: "api".to_string(),
                    url: "http://localhost:8080".to_string(),
                    health_path: "/health".to_string(),
                    timeout_seconds: 30,
                }],
                deployment_tool: "docker".to_string(),
            },
        );

        Self {
            environments,
            alerts: AlertConfig {
                enabled: false,
                webhook_url: None,
                email: None,
                thresholds: ThresholdConfig {
                    response_time_ms: 5000,
                    error_rate_percent: 5.0,
                    consecutive_failures: 3,
                },
            },
            monitoring: MonitoringConfig {
                interval_seconds: 60,
                retry_attempts: 3,
                timeout_seconds: 30,
            },
        }
    }
}