use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::Path;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Config {
    pub server: ServerConfig,
    pub environments: Vec<EnvironmentConfig>,
    pub metrics: MetricsConfig,
    pub alerts: AlertsConfig,
    pub logging: LoggingConfig,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct ServerConfig {
    pub host: String,
    pub port: u16,
    pub check_interval_seconds: u64,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct EnvironmentConfig {
    pub name: String,
    pub url: String,
    pub health_endpoint: Option<String>,
    pub deployment_endpoint: Option<String>,
    pub tags: Option<Vec<String>>,
    pub timeout_ms: Option<u64>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct MetricsConfig {
    pub retention_days: u32,
    pub collection_interval_seconds: u64,
    pub thresholds: HashMap<String, f64>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct AlertsConfig {
    pub enabled: bool,
    pub webhook_url: Option<String>,
    pub email_smtp_host: Option<String>,
    pub email_from: Option<String>,
    pub email_to: Vec<String>,
    pub cooldown_minutes: u32,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct LoggingConfig {
    pub level: String,
    pub file: Option<String>,
}

impl Config {
    pub fn load_from_file<P: AsRef<Path>>(path: P) -> Result<Self, Box<dyn std::error::Error>> {
        let content = fs::read_to_string(path)?;
        let config: Config = toml::from_str(&content)?;
        Ok(config)
    }

    pub fn save_to_file<P: AsRef<Path>>(&self, path: P) -> Result<(), Box<dyn std::error::Error>> {
        let content = toml::to_string_pretty(self)?;
        fs::write(path, content)?;
        Ok(())
    }

    pub fn get_environment_by_name(&self, name: &str) -> Option<&EnvironmentConfig> {
        self.environments.iter().find(|env| env.name == name)
    }
}

impl Default for Config {
    fn default() -> Self {
        Self {
            server: ServerConfig {
                host: "127.0.0.1".to_string(),
                port: 8080,
                check_interval_seconds: 60,
            },
            environments: vec![
                EnvironmentConfig {
                    name: "production".to_string(),
                    url: "https://api.production.example.com".to_string(),
                    health_endpoint: Some("/api/health".to_string()),
                    deployment_endpoint: None,
                    tags: Some(vec!["critical".to_string()]),
                    timeout_ms: Some(10000),
                },
                EnvironmentConfig {
                    name: "staging".to_string(),
                    url: "https://api.staging.example.com".to_string(),
                    health_endpoint: Some("/api/health".to_string()),
                    deployment_endpoint: None,
                    tags: Some(vec!["staging".to_string()]),
                    timeout_ms: Some(5000),
                },
            ],
            metrics: MetricsConfig {
                retention_days: 30,
                collection_interval_seconds: 30,
                thresholds: {
                    let mut thresholds = HashMap::new();
                    thresholds.insert("response_time_ms".to_string(), 1000.0);
                    thresholds.insert("error_rate".to_string(), 0.05);
                    thresholds.insert("cpu_usage".to_string(), 0.8);
                    thresholds.insert("memory_usage".to_string(), 0.9);
                    thresholds
                },
            },
            alerts: AlertsConfig {
                enabled: true,
                webhook_url: None,
                email_smtp_host: None,
                email_from: None,
                email_to: Vec::new(),
                cooldown_minutes: 15,
            },
            logging: LoggingConfig {
                level: "info".to_string(),
                file: None,
            },
        }
    }
}