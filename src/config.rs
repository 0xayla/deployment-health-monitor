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
    pub health_endpoints: Vec<HealthEndpoint>,
    pub deployment_config: Option<DeploymentConfig>,
    pub alert_settings: AlertSettings,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HealthEndpoint {
    pub name: String,
    pub url: String,
    pub method: HttpMethod,
    pub expected_status: u16,
    pub timeout_seconds: u64,
    pub headers: Option<HashMap<String, String>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeploymentConfig {
    pub tool: DeploymentTool,
    pub config: HashMap<String, String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AlertSettings {
    pub enabled: bool,
    pub failure_threshold: u32,
    pub recovery_threshold: u32,
    pub notification_channels: Vec<NotificationChannel>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GlobalSettings {
    pub check_interval_seconds: u64,
    pub max_concurrent_checks: usize,
    pub log_level: String,
    pub metrics_retention_days: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum HttpMethod {
    GET,
    POST,
    PUT,
    HEAD,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum DeploymentTool {
    Kubernetes,
    Docker,
    Ansible,
    Terraform,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum NotificationChannel {
    Slack { webhook_url: String },
    Email { recipients: Vec<String> },
    Webhook { url: String, headers: Option<HashMap<String, String>> },
}

impl Config {
    pub fn load_from_file<P: AsRef<Path>>(path: P) -> Result<Self, ConfigError> {
        let content = fs::read_to_string(path)
            .map_err(|e| ConfigError::FileRead(e.to_string()))?;
        
        serde_yaml::from_str(&content)
            .map_err(|e| ConfigError::Parse(e.to_string()))
    }
    
    pub fn save_to_file<P: AsRef<Path>>(&self, path: P) -> Result<(), ConfigError> {
        let content = serde_yaml::to_string(self)
            .map_err(|e| ConfigError::Serialize(e.to_string()))?;
        
        fs::write(path, content)
            .map_err(|e| ConfigError::FileWrite(e.to_string()))
    }
    
    pub fn default() -> Self {
        let mut environments = HashMap::new();
        
        environments.insert(
            "production".to_string(),
            Environment {
                name: "production".to_string(),
                health_endpoints: vec![
                    HealthEndpoint {
                        name: "api-health".to_string(),
                        url: "https://api.example.com/health".to_string(),
                        method: HttpMethod::GET,
                        expected_status: 200,
                        timeout_seconds: 30,
                        headers: None,
                    }
                ],
                deployment_config: None,
                alert_settings: AlertSettings {
                    enabled: true,
                    failure_threshold: 3,
                    recovery_threshold: 2,
                    notification_channels: vec![],
                },
            }
        );
        
        Config {
            environments,
            global_settings: GlobalSettings {
                check_interval_seconds: 60,
                max_concurrent_checks: 10,
                log_level: "info".to_string(),
                metrics_retention_days: 30,
            },
        }
    }
}

#[derive(Debug, thiserror::Error)]
pub enum ConfigError {
    #[error("Failed to read config file: {0}")]
    FileRead(String),
    #[error("Failed to write config file: {0}")]
    FileWrite(String),
    #[error("Failed to parse config: {0}")]
    Parse(String),
    #[error("Failed to serialize config: {0}")]
    Serialize(String),
}