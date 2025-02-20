use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::Path;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub environments: HashMap<String, Environment>,
    pub global_settings: GlobalSettings,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Environment {
    pub name: String,
    pub endpoints: Vec<HealthEndpoint>,
    pub deployment_info: Option<DeploymentInfo>,
    pub thresholds: HealthThresholds,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HealthEndpoint {
    pub name: String,
    pub url: String,
    pub method: String,
    pub timeout_seconds: u64,
    pub expected_status: u16,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeploymentInfo {
    pub tool: String, // "kubernetes", "docker", "systemd", etc.
    pub namespace: Option<String>,
    pub service_name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HealthThresholds {
    pub response_time_ms: u64,
    pub error_rate_percent: f32,
    pub consecutive_failures: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GlobalSettings {
    pub check_interval_seconds: u64,
    pub alert_cooldown_minutes: u64,
    pub log_level: String,
    pub max_concurrent_checks: usize,
}

impl Config {
    pub fn from_file<P: AsRef<Path>>(path: P) -> Result<Self, Box<dyn std::error::Error>> {
        let content = fs::read_to_string(path)?;
        let config: Config = toml::from_str(&content)?;
        Ok(config)
    }

    pub fn get_environment(&self, name: &str) -> Option<&Environment> {
        self.environments.get(name)
    }

    pub fn list_environments(&self) -> Vec<&str> {
        self.environments.keys().map(|s| s.as_str()).collect()
    }
}

impl Default for Config {
    fn default() -> Self {
        let mut environments = HashMap::new();
        
        // Default development environment
        environments.insert(
            "development".to_string(),
            Environment {
                name: "development".to_string(),
                endpoints: vec![
                    HealthEndpoint {
                        name: "api-health".to_string(),
                        url: "http://localhost:8080/health".to_string(),
                        method: "GET".to_string(),
                        timeout_seconds: 5,
                        expected_status: 200,
                    }
                ],
                deployment_info: None,
                thresholds: HealthThresholds {
                    response_time_ms: 1000,
                    error_rate_percent: 5.0,
                    consecutive_failures: 3,
                },
            },
        );

        Config {
            environments,
            global_settings: GlobalSettings {
                check_interval_seconds: 30,
                alert_cooldown_minutes: 5,
                log_level: "info".to_string(),
                max_concurrent_checks: 10,
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_config() {
        let config = Config::default();
        assert!(!config.environments.is_empty());
        assert!(config.get_environment("development").is_some());
    }

    #[test]
    fn test_list_environments() {
        let config = Config::default();
        let envs = config.list_environments();
        assert!(envs.contains(&"development"));
    }
}