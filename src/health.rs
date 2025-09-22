use crate::config::Config;
use crate::metrics::{MetricValue, MetricsCollector};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tokio::time;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HealthStatus {
    pub environment: String,
    pub service: String,
    pub status: ServiceStatus,
    pub metrics: HashMap<String, MetricValue>,
    pub last_updated: u64,
    pub error_message: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum ServiceStatus {
    Healthy,
    Warning,
    Critical,
    Unknown,
}

pub struct HealthChecker {
    config: Config,
    metrics_collector: MetricsCollector,
}

impl HealthChecker {
    pub fn new(config: Config) -> Self {
        let metrics_collector = MetricsCollector::new(config.clone());
        Self {
            config,
            metrics_collector,
        }
    }

    pub async fn check_health(&self, environment: &str, service: &str) -> HealthStatus {
        let metrics = match self.metrics_collector.collect_metrics(environment, service).await {
            Ok(m) => m,
            Err(e) => {
                return HealthStatus {
                    environment: environment.to_string(),
                    service: service.to_string(),
                    status: ServiceStatus::Unknown,
                    metrics: HashMap::new(),
                    last_updated: current_timestamp(),
                    error_message: Some(format!("Failed to collect metrics: {}", e)),
                };
            }
        };

        let status = self.evaluate_health(&metrics);
        
        HealthStatus {
            environment: environment.to_string(),
            service: service.to_string(),
            status,
            metrics,
            last_updated: current_timestamp(),
            error_message: None,
        }
    }

    fn evaluate_health(&self, metrics: &HashMap<String, MetricValue>) -> ServiceStatus {
        let mut critical_count = 0;
        let mut warning_count = 0;
        let mut total_checks = 0;

        for (metric_name, metric_value) in metrics {
            // Skip null or invalid metric values
            let value = match self.extract_numeric_value(metric_value) {
                Some(v) => v,
                None => {
                    // Log warning for null/invalid metrics but don't fail health check
                    eprintln!("Warning: Null or invalid metric value for {}: {:?}", metric_name, metric_value);
                    continue;
                }
            };

            if let Some(thresholds) = self.config.metric_thresholds.get(metric_name) {
                total_checks += 1;
                
                if value >= thresholds.critical {
                    critical_count += 1;
                } else if value >= thresholds.warning {
                    warning_count += 1;
                }
            }
        }

        // If no valid metrics were found, return Unknown status
        if total_checks == 0 {
            return ServiceStatus::Unknown;
        }

        if critical_count > 0 {
            ServiceStatus::Critical
        } else if warning_count > 0 {
            ServiceStatus::Warning
        } else {
            ServiceStatus::Healthy
        }
    }

    fn extract_numeric_value(&self, metric_value: &MetricValue) -> Option<f64> {
        match metric_value {
            MetricValue::Float(f) => {
                if f.is_finite() && !f.is_nan() {
                    Some(*f)
                } else {
                    None
                }
            },
            MetricValue::Integer(i) => Some(*i as f64),
            MetricValue::String(s) => {
                // Try to parse string as number
                s.trim().parse::<f64>().ok().and_then(|f| {
                    if f.is_finite() && !f.is_nan() {
                        Some(f)
                    } else {
                        None
                    }
                })
            },
            MetricValue::Boolean(b) => Some(if *b { 1.0 } else { 0.0 }),
            MetricValue::Null => None,
        }
    }

    pub async fn start_monitoring(&self) {
        let mut interval = time::interval(Duration::from_secs(self.config.check_interval));

        loop {
            interval.tick().await;

            for env_config in &self.config.environments {
                for service in &env_config.services {
                    let health_status = self.check_health(&env_config.name, &service.name).await;
                    
                    // Log health status
                    match health_status.status {
                        ServiceStatus::Critical => {
                            eprintln!("CRITICAL: {} in {} is unhealthy", service.name, env_config.name);
                        }
                        ServiceStatus::Warning => {
                            println!("WARNING: {} in {} has warnings", service.name, env_config.name);
                        }
                        ServiceStatus::Healthy => {
                            println!("OK: {} in {} is healthy", service.name, env_config.name);
                        }
                        ServiceStatus::Unknown => {
                            println!("UNKNOWN: {} in {} status unknown: {}", 
                                service.name, env_config.name, 
                                health_status.error_message.unwrap_or_else(|| "No metrics available".to_string()));
                        }
                    }
                }
            }
        }
    }
}

fn current_timestamp() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_else(|_| Duration::from_secs(0))
        .as_secs()
}