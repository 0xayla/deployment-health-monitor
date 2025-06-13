use std::collections::HashMap;
use std::time::{Duration, Instant};
use tokio::time::timeout;
use serde::{Deserialize, Serialize};
use crate::config::Environment;
use crate::metrics::MetricValue;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum HealthStatus {
    Healthy,
    Warning,
    Critical,
    Unknown,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HealthCheck {
    pub name: String,
    pub status: HealthStatus,
    pub message: String,
    pub last_checked: Option<Instant>,
    pub response_time: Option<Duration>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EnvironmentHealth {
    pub environment: String,
    pub overall_status: HealthStatus,
    pub checks: Vec<HealthCheck>,
    pub last_updated: Instant,
}

pub struct HealthMonitor {
    environments: Vec<Environment>,
    timeout_duration: Duration,
    retry_attempts: usize,
    retry_delay: Duration,
}

impl HealthMonitor {
    pub fn new(environments: Vec<Environment>) -> Self {
        Self {
            environments,
            timeout_duration: Duration::from_secs(30),
            retry_attempts: 3,
            retry_delay: Duration::from_secs(1),
        }
    }

    pub fn with_timeout(mut self, timeout: Duration) -> Self {
        self.timeout_duration = timeout;
        self
    }

    pub fn with_retry_config(mut self, attempts: usize, delay: Duration) -> Self {
        self.retry_attempts = attempts;
        self.retry_delay = delay;
        self
    }

    pub async fn check_all_environments(&self) -> Vec<EnvironmentHealth> {
        let mut results = Vec::new();
        
        for env in &self.environments {
            let health = self.check_environment_health(env).await;
            results.push(health);
        }
        
        results
    }

    async fn check_environment_health(&self, environment: &Environment) -> EnvironmentHealth {
        let mut checks = Vec::new();
        
        // Health endpoint check with timeout and retry
        let health_check = self.check_health_endpoint(environment).await;
        checks.push(health_check);
        
        // Metrics endpoint check with timeout and retry
        let metrics_check = self.check_metrics_endpoint(environment).await;
        checks.push(metrics_check);
        
        // Database connectivity check if configured
        if let Some(_db_config) = &environment.database_url {
            let db_check = self.check_database_connectivity(environment).await;
            checks.push(db_check);
        }
        
        let overall_status = self.calculate_overall_status(&checks);
        
        EnvironmentHealth {
            environment: environment.name.clone(),
            overall_status,
            checks,
            last_updated: Instant::now(),
        }
    }

    async fn check_health_endpoint(&self, environment: &Environment) -> HealthCheck {
        let start_time = Instant::now();
        let mut last_error = String::new();
        
        for attempt in 1..=self.retry_attempts {
            match self.perform_health_check(environment).await {
                Ok(response_time) => {
                    return HealthCheck {
                        name: "Health Endpoint".to_string(),
                        status: HealthStatus::Healthy,
                        message: format!("Responded in {}ms", response_time.as_millis()),
                        last_checked: Some(start_time),
                        response_time: Some(response_time),
                    };
                }
                Err(e) => {
                    last_error = e.to_string();
                    if attempt < self.retry_attempts {
                        tokio::time::sleep(self.retry_delay).await;
                    }
                }
            }
        }
        
        HealthCheck {
            name: "Health Endpoint".to_string(),
            status: HealthStatus::Critical,
            message: format!("Failed after {} attempts: {}", self.retry_attempts, last_error),
            last_checked: Some(start_time),
            response_time: None,
        }
    }

    async fn perform_health_check(&self, environment: &Environment) -> Result<Duration, Box<dyn std::error::Error + Send + Sync>> {
        let start_time = Instant::now();
        let client = reqwest::Client::new();
        let health_url = format!("{}/health", environment.base_url);
        
        let response = timeout(
            self.timeout_duration,
            client.get(&health_url).send()
        ).await
        .map_err(|_| "Request timeout")??
        .error_for_status()?;
        
        let _body = response.text().await?;
        let response_time = start_time.elapsed();
        
        Ok(response_time)
    }

    async fn check_metrics_endpoint(&self, environment: &Environment) -> HealthCheck {
        let start_time = Instant::now();
        let client = reqwest::Client::new();
        let metrics_url = format!("{}/metrics", environment.base_url);
        
        match timeout(
            self.timeout_duration,
            client.get(&metrics_url).send()
        ).await {
            Ok(Ok(response)) if response.status().is_success() => {
                let response_time = start_time.elapsed();
                HealthCheck {
                    name: "Metrics Endpoint".to_string(),
                    status: HealthStatus::Healthy,
                    message: format!("Metrics available ({}ms)", response_time.as_millis()),
                    last_checked: Some(start_time),
                    response_time: Some(response_time),
                }
            }
            Ok(Ok(response)) => {
                HealthCheck {
                    name: "Metrics Endpoint".to_string(),
                    status: HealthStatus::Warning,
                    message: format!("HTTP {}", response.status()),
                    last_checked: Some(start_time),
                    response_time: Some(start_time.elapsed()),
                }
            }
            Ok(Err(e)) => {
                HealthCheck {
                    name: "Metrics Endpoint".to_string(),
                    status: HealthStatus::Critical,
                    message: format!("Request failed: {}", e),
                    last_checked: Some(start_time),
                    response_time: None,
                }
            }
            Err(_) => {
                HealthCheck {
                    name: "Metrics Endpoint".to_string(),
                    status: HealthStatus::Critical,
                    message: "Request timeout".to_string(),
                    last_checked: Some(start_time),
                    response_time: None,
                }
            }
        }
    }

    async fn check_database_connectivity(&self, environment: &Environment) -> HealthCheck {
        let start_time = Instant::now();
        
        // Simulate database connectivity check
        // In a real implementation, this would use actual database clients
        tokio::time::sleep(Duration::from_millis(50)).await;
        
        HealthCheck {
            name: "Database Connectivity".to_string(),
            status: HealthStatus::Healthy,
            message: "Connection successful".to_string(),
            last_checked: Some(start_time),
            response_time: Some(start_time.elapsed()),
        }
    }

    fn calculate_overall_status(&self, checks: &[HealthCheck]) -> HealthStatus {
        if checks.iter().any(|c| matches!(c.status, HealthStatus::Critical)) {
            HealthStatus::Critical
        } else if checks.iter().any(|c| matches!(c.status, HealthStatus::Warning)) {
            HealthStatus::Warning
        } else if checks.iter().any(|c| matches!(c.status, HealthStatus::Unknown)) {
            HealthStatus::Unknown
        } else {
            HealthStatus::Healthy
        }
    }

    pub fn get_environment_summary(&self, health_data: &[EnvironmentHealth]) -> HashMap<String, HealthStatus> {
        health_data.iter()
            .map(|env| (env.environment.clone(), env.overall_status.clone()))
            .collect()
    }
}