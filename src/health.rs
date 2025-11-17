use crate::metrics::{Metric, MetricValue};
use crate::config::Config;
use crate::{Error, Result};
use std::collections::HashMap;
use std::time::{Duration, SystemTime};

#[derive(Debug, Clone)]
pub struct HealthCheck {
    pub name: String,
    pub endpoint: String,
    pub timeout: Duration,
    pub expected_status: u16,
    pub critical: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub enum HealthStatus {
    Healthy,
    Degraded,
    Unhealthy,
    Unknown,
}

#[derive(Debug, Clone)]
pub struct HealthReport {
    pub status: HealthStatus,
    pub checks: Vec<CheckResult>,
    pub timestamp: SystemTime,
    pub overall_score: f64,
}

#[derive(Debug, Clone)]
pub struct CheckResult {
    pub name: String,
    pub status: HealthStatus,
    pub response_time: Duration,
    pub error: Option<String>,
    pub metrics: HashMap<String, MetricValue>,
}

pub struct HealthMonitor {
    client: reqwest::Client,
    checks: Vec<HealthCheck>,
}

impl HealthMonitor {
    pub fn new(config: &Config) -> Result<Self> {
        let client = reqwest::Client::builder()
            .timeout(Duration::from_secs(30))
            .build()
            .map_err(|e| Error::Network(format!("Failed to create HTTP client: {}", e)))?;

        let checks = config.health_checks.iter()
            .map(|check_config| HealthCheck {
                name: check_config.name.clone(),
                endpoint: check_config.endpoint.clone(),
                timeout: Duration::from_secs(check_config.timeout_seconds),
                expected_status: check_config.expected_status,
                critical: check_config.critical,
            })
            .collect();

        Ok(Self { client, checks })
    }

    pub async fn run_health_checks(&self) -> Result<HealthReport> {
        let mut results = Vec::new();
        
        for check in &self.checks {
            let result = self.perform_check(check).await;
            results.push(result);
        }

        let overall_status = self.calculate_overall_status(&results);
        let overall_score = self.calculate_health_score(&results);

        Ok(HealthReport {
            status: overall_status,
            checks: results,
            timestamp: SystemTime::now(),
            overall_score,
        })
    }

    async fn perform_check(&self, check: &HealthCheck) -> CheckResult {
        let start_time = std::time::Instant::now();
        
        match self.client
            .get(&check.endpoint)
            .timeout(check.timeout)
            .send()
            .await
        {
            Ok(response) => {
                let response_time = start_time.elapsed();
                let status_code = response.status().as_u16();
                
                let status = if status_code == check.expected_status {
                    HealthStatus::Healthy
                } else {
                    HealthStatus::Unhealthy
                };

                let mut metrics = HashMap::new();
                metrics.insert("response_time_ms".to_string(), 
                    MetricValue::Float(response_time.as_millis() as f64));
                metrics.insert("status_code".to_string(), 
                    MetricValue::Integer(status_code as i64));

                CheckResult {
                    name: check.name.clone(),
                    status,
                    response_time,
                    error: None,
                    metrics,
                }
            }
            Err(e) => {
                let response_time = start_time.elapsed();
                let mut metrics = HashMap::new();
                metrics.insert("response_time_ms".to_string(), 
                    MetricValue::Float(response_time.as_millis() as f64));

                CheckResult {
                    name: check.name.clone(),
                    status: HealthStatus::Unhealthy,
                    response_time,
                    error: Some(e.to_string()),
                    metrics,
                }
            }
        }
    }

    fn calculate_overall_status(&self, results: &[CheckResult]) -> HealthStatus {
        let critical_checks: Vec<_> = results.iter()
            .zip(&self.checks)
            .filter(|(_, check)| check.critical)
            .map(|(result, _)| result)
            .collect();

        // If any critical check is unhealthy, overall status is unhealthy
        if critical_checks.iter().any(|r| r.status == HealthStatus::Unhealthy) {
            return HealthStatus::Unhealthy;
        }

        let healthy_count = results.iter().filter(|r| r.status == HealthStatus::Healthy).count();
        let total_count = results.len();

        if total_count == 0 {
            HealthStatus::Unknown
        } else if healthy_count == total_count {
            HealthStatus::Healthy
        } else if healthy_count as f64 / total_count as f64 >= 0.7 {
            HealthStatus::Degraded
        } else {
            HealthStatus::Unhealthy
        }
    }

    fn calculate_health_score(&self, results: &[CheckResult]) -> f64 {
        if results.is_empty() {
            return 0.0;
        }

        let total_weight: f64 = self.checks.iter()
            .map(|check| if check.critical { 2.0 } else { 1.0 })
            .sum();

        let weighted_score: f64 = results.iter()
            .zip(&self.checks)
            .map(|(result, check)| {
                let base_score = match result.status {
                    HealthStatus::Healthy => 1.0,
                    HealthStatus::Degraded => 0.5,
                    HealthStatus::Unhealthy | HealthStatus::Unknown => 0.0,
                };
                let weight = if check.critical { 2.0 } else { 1.0 };
                base_score * weight
            })
            .sum();

        (weighted_score / total_weight) * 100.0
    }
}