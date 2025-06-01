use std::time::{Duration, Instant};
use tokio::time::timeout;
use crate::config::Config;
use crate::metrics::MetricValue;

#[derive(Debug, Clone)]
pub struct HealthCheck {
    pub endpoint: String,
    pub timeout: Duration,
    pub expected_status: u16,
}

#[derive(Debug, Clone)]
pub struct HealthStatus {
    pub is_healthy: bool,
    pub response_time: Duration,
    pub status_code: Option<u16>,
    pub error_message: Option<String>,
    pub timestamp: Instant,
}

const DEFAULT_TIMEOUT: Duration = Duration::from_secs(30);
const MAX_RETRIES: usize = 3;
const RETRY_DELAY: Duration = Duration::from_secs(1);

impl HealthCheck {
    pub fn new(endpoint: String) -> Self {
        Self {
            endpoint,
            timeout: DEFAULT_TIMEOUT,
            expected_status: 200,
        }
    }

    pub fn with_timeout(mut self, timeout: Duration) -> Self {
        self.timeout = timeout;
        self
    }

    pub fn with_expected_status(mut self, status: u16) -> Self {
        self.expected_status = status;
        self
    }

    pub async fn check_health(&self) -> HealthStatus {
        let start_time = Instant::now();
        
        for attempt in 1..=MAX_RETRIES {
            match self.perform_check().await {
                Ok(status) => return status,
                Err(error) => {
                    if attempt == MAX_RETRIES {
                        return HealthStatus {
                            is_healthy: false,
                            response_time: start_time.elapsed(),
                            status_code: None,
                            error_message: Some(format!("Failed after {} attempts: {}", MAX_RETRIES, error)),
                            timestamp: start_time,
                        };
                    }
                    tokio::time::sleep(RETRY_DELAY).await;
                }
            }
        }
        
        // This should never be reached due to the loop above
        unreachable!()
    }

    async fn perform_check(&self) -> Result<HealthStatus, String> {
        let start_time = Instant::now();
        
        let client = reqwest::Client::builder()
            .timeout(self.timeout)
            .build()
            .map_err(|e| format!("Failed to create HTTP client: {}", e))?;

        let response_result = timeout(
            self.timeout,
            client.get(&self.endpoint).send()
        ).await;

        let response = match response_result {
            Ok(Ok(resp)) => resp,
            Ok(Err(e)) => {
                return Ok(HealthStatus {
                    is_healthy: false,
                    response_time: start_time.elapsed(),
                    status_code: None,
                    error_message: Some(format!("HTTP request failed: {}", e)),
                    timestamp: start_time,
                });
            },
            Err(_) => {
                return Ok(HealthStatus {
                    is_healthy: false,
                    response_time: self.timeout,
                    status_code: None,
                    error_message: Some("Request timed out".to_string()),
                    timestamp: start_time,
                });
            }
        };

        let status_code = response.status().as_u16();
        let response_time = start_time.elapsed();
        let is_healthy = status_code == self.expected_status;

        Ok(HealthStatus {
            is_healthy,
            response_time,
            status_code: Some(status_code),
            error_message: if !is_healthy {
                Some(format!("Expected status {}, got {}", self.expected_status, status_code))
            } else {
                None
            },
            timestamp: start_time,
        })
    }
}

pub async fn check_environment_health(config: &Config) -> Result<Vec<HealthStatus>, Box<dyn std::error::Error>> {
    let mut health_statuses = Vec::new();
    
    for environment in &config.environments {
        for endpoint in &environment.endpoints {
            let health_check = HealthCheck::new(endpoint.url.clone())
                .with_timeout(Duration::from_secs(endpoint.timeout_seconds))
                .with_expected_status(endpoint.expected_status.unwrap_or(200));
            
            let status = health_check.check_health().await;
            health_statuses.push(status);
        }
    }
    
    Ok(health_statuses)
}