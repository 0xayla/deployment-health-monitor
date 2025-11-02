use crate::config::Config;
use crate::environment::Environment;
use crate::metrics::{HealthMetric, MetricType};
use reqwest::Client;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::time::{Duration, Instant};
use tokio::time::timeout;
use tracing::{debug, error, warn};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HealthCheck {
    pub name: String,
    pub url: String,
    pub method: String,
    pub expected_status: u16,
    pub timeout_seconds: u64,
    pub headers: HashMap<String, String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum HealthStatus {
    Healthy,
    Degraded,
    Unhealthy,
    Unknown,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HealthResult {
    pub check_name: String,
    pub status: HealthStatus,
    pub response_time_ms: u64,
    pub status_code: Option<u16>,
    pub error: Option<String>,
    pub timestamp: chrono::DateTime<chrono::Utc>,
}

pub struct HealthChecker {
    client: Client,
    checks: Vec<HealthCheck>,
}

impl HealthChecker {
    pub fn new(config: &Config) -> Result<Self, Box<dyn std::error::Error>> {
        let client = Client::builder()
            .timeout(Duration::from_secs(30))
            .build()?;

        let checks = config.health_checks.clone().unwrap_or_default();
        
        Ok(Self {
            client,
            checks,
        })
    }

    pub async fn run_checks(&self, environment: &Environment) -> Vec<HealthResult> {
        let mut results = Vec::new();
        
        for check in &self.checks {
            let result = self.execute_check(check, environment).await;
            results.push(result);
        }
        
        results
    }

    async fn execute_check(&self, check: &HealthCheck, environment: &Environment) -> HealthResult {
        let start_time = Instant::now();
        let check_timeout = Duration::from_secs(check.timeout_seconds);
        
        debug!("Executing health check: {} for environment: {}", check.name, environment.name);
        
        let url = check.url.replace("{environment}", &environment.name);
        
        let request_future = async {
            let mut request_builder = match check.method.to_uppercase().as_str() {
                "GET" => self.client.get(&url),
                "POST" => self.client.post(&url),
                "PUT" => self.client.put(&url),
                "HEAD" => self.client.head(&url),
                _ => self.client.get(&url),
            };
            
            for (key, value) in &check.headers {
                request_builder = request_builder.header(key, value);
            }
            
            request_builder.send().await
        };
        
        let result = match timeout(check_timeout, request_future).await {
            Ok(Ok(response)) => {
                let response_time = start_time.elapsed().as_millis() as u64;
                let status_code = response.status().as_u16();
                
                let status = if status_code == check.expected_status {
                    HealthStatus::Healthy
                } else if status_code >= 500 {
                    HealthStatus::Unhealthy
                } else {
                    HealthStatus::Degraded
                };
                
                HealthResult {
                    check_name: check.name.clone(),
                    status,
                    response_time_ms: response_time,
                    status_code: Some(status_code),
                    error: None,
                    timestamp: chrono::Utc::now(),
                }
            },
            Ok(Err(e)) => {
                let response_time = start_time.elapsed().as_millis() as u64;
                let error_message = if e.is_timeout() {
                    format!("Request timeout after {}s", check.timeout_seconds)
                } else if e.is_connect() {
                    format!("Connection error: {}", e)
                } else {
                    format!("Request failed: {}", e)
                };
                
                warn!("Health check failed for {}: {}", check.name, error_message);
                
                HealthResult {
                    check_name: check.name.clone(),
                    status: HealthStatus::Unhealthy,
                    response_time_ms: response_time,
                    status_code: None,
                    error: Some(error_message),
                    timestamp: chrono::Utc::now(),
                }
            },
            Err(_) => {
                let response_time = start_time.elapsed().as_millis() as u64;
                let error_message = format!("Health check timeout after {}s", check.timeout_seconds);
                
                error!("Health check timed out for {}: {}", check.name, error_message);
                
                HealthResult {
                    check_name: check.name.clone(),
                    status: HealthStatus::Unhealthy,
                    response_time_ms: response_time,
                    status_code: None,
                    error: Some(error_message),
                    timestamp: chrono::Utc::now(),
                }
            }
        };
        
        result
    }

    pub fn convert_to_metrics(&self, results: &[HealthResult], environment: &Environment) -> Vec<HealthMetric> {
        let mut metrics = Vec::new();
        
        for result in results {
            // Response time metric
            metrics.push(HealthMetric {
                name: format!("{}_response_time", result.check_name),
                value: result.response_time_ms as f64,
                unit: "ms".to_string(),
                metric_type: MetricType::Gauge,
                environment: environment.name.clone(),
                timestamp: result.timestamp,
                tags: HashMap::from([
                    ("check".to_string(), result.check_name.clone()),
                    ("status".to_string(), format!("{:?}", result.status)),
                ]),
            });
            
            // Health status metric (1 = healthy, 0.5 = degraded, 0 = unhealthy)
            let health_value = match result.status {
                HealthStatus::Healthy => 1.0,
                HealthStatus::Degraded => 0.5,
                HealthStatus::Unhealthy => 0.0,
                HealthStatus::Unknown => 0.0,
            };
            
            metrics.push(HealthMetric {
                name: format!("{}_health_status", result.check_name),
                value: health_value,
                unit: "status".to_string(),
                metric_type: MetricType::Gauge,
                environment: environment.name.clone(),
                timestamp: result.timestamp,
                tags: HashMap::from([
                    ("check".to_string(), result.check_name.clone()),
                    ("error".to_string(), result.error.clone().unwrap_or("none".to_string())),
                ]),
            });
        }
        
        metrics
    }
}