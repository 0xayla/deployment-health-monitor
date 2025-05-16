use std::time::Duration;
use serde::{Deserialize, Serialize};
use tokio::time::sleep;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HealthStatus {
    pub service_name: String,
    pub environment: String,
    pub is_healthy: bool,
    pub response_time_ms: u64,
    pub last_checked: chrono::DateTime<chrono::Utc>,
    pub error_message: Option<String>,
}

#[derive(Debug, Clone)]
pub struct HealthChecker {
    pub timeout: Duration,
    pub retry_count: u32,
}

impl Default for HealthChecker {
    fn default() -> Self {
        Self {
            timeout: Duration::from_secs(10),
            retry_count: 3,
        }
    }
}

impl HealthChecker {
    pub fn new(timeout: Duration, retry_count: u32) -> Self {
        Self {
            timeout,
            retry_count,
        }
    }

    pub async fn check_health(&self, endpoint: &str, service_name: &str, environment: &str) -> HealthStatus {
        let start_time = std::time::Instant::now();
        let mut last_error = None;

        for attempt in 0..=self.retry_count {
            if attempt > 0 {
                sleep(Duration::from_millis(500 * attempt as u64)).await;
            }

            match self.perform_health_check(endpoint).await {
                Ok(_) => {
                    let response_time = start_time.elapsed().as_millis() as u64;
                    return HealthStatus {
                        service_name: service_name.to_string(),
                        environment: environment.to_string(),
                        is_healthy: true,
                        response_time_ms: response_time,
                        last_checked: chrono::Utc::now(),
                        error_message: None,
                    };
                }
                Err(e) => {
                    last_error = Some(e.to_string());
                }
            }
        }

        let response_time = start_time.elapsed().as_millis() as u64;
        HealthStatus {
            service_name: service_name.to_string(),
            environment: environment.to_string(),
            is_healthy: false,
            response_time_ms: response_time,
            last_checked: chrono::Utc::now(),
            error_message: last_error,
        }
    }

    async fn perform_health_check(&self, endpoint: &str) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        // Placeholder for actual HTTP health check implementation
        // This would use reqwest or similar HTTP client
        if endpoint.contains("fail") {
            return Err("Health check failed".into());
        }
        
        // Simulate network delay
        sleep(Duration::from_millis(100)).await;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_health_checker_success() {
        let checker = HealthChecker::default();
        let status = checker.check_health("http://example.com/health", "test-service", "production").await;
        
        assert!(status.is_healthy);
        assert_eq!(status.service_name, "test-service");
        assert_eq!(status.environment, "production");
        assert!(status.error_message.is_none());
    }

    #[tokio::test]
    async fn test_health_checker_failure() {
        let checker = HealthChecker::default();
        let status = checker.check_health("http://fail.com/health", "test-service", "staging").await;
        
        assert!(!status.is_healthy);
        assert!(status.error_message.is_some());
    }
}