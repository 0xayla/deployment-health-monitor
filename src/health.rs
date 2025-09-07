use crate::config::EnvironmentConfig;
use crate::metrics::{MetricValue, MetricType};
use std::collections::HashMap;
use std::error::Error;
use std::fmt;

#[derive(Debug, Clone)]
pub struct HealthCheck {
    pub environment: String,
    pub service: String,
    pub status: HealthStatus,
    pub metrics: HashMap<String, MetricValue>,
    pub timestamp: chrono::DateTime<chrono::Utc>,
    pub error_message: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum HealthStatus {
    Healthy,
    Warning,
    Critical,
    Unknown,
}

#[derive(Debug)]
pub enum HealthError {
    InvalidMetricValue(String),
    ServiceUnavailable(String),
    ConfigurationError(String),
    ParseError(String),
}

impl fmt::Display for HealthError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            HealthError::InvalidMetricValue(msg) => write!(f, "Invalid metric value: {}", msg),
            HealthError::ServiceUnavailable(msg) => write!(f, "Service unavailable: {}", msg),
            HealthError::ConfigurationError(msg) => write!(f, "Configuration error: {}", msg),
            HealthError::ParseError(msg) => write!(f, "Parse error: {}", msg),
        }
    }
}

impl Error for HealthError {}

pub struct HealthMonitor {
    environments: Vec<EnvironmentConfig>,
}

impl HealthMonitor {
    pub fn new(environments: Vec<EnvironmentConfig>) -> Self {
        Self { environments }
    }

    pub async fn check_all_environments(&self) -> Vec<HealthCheck> {
        let mut checks = Vec::new();
        
        for env in &self.environments {
            match self.check_environment(env).await {
                Ok(env_checks) => checks.extend(env_checks),
                Err(e) => {
                    eprintln!("Error checking environment {}: {}", env.name, e);
                    checks.push(HealthCheck {
                        environment: env.name.clone(),
                        service: "system".to_string(),
                        status: HealthStatus::Unknown,
                        metrics: HashMap::new(),
                        timestamp: chrono::Utc::now(),
                        error_message: Some(e.to_string()),
                    });
                }
            }
        }
        
        checks
    }

    async fn check_environment(&self, env: &EnvironmentConfig) -> Result<Vec<HealthCheck>, HealthError> {
        let mut checks = Vec::new();
        
        for service in &env.services {
            let check = self.check_service(env, service).await?;
            checks.push(check);
        }
        
        Ok(checks)
    }

    async fn check_service(&self, env: &EnvironmentConfig, service: &str) -> Result<HealthCheck, HealthError> {
        let mut metrics = HashMap::new();
        let mut status = HealthStatus::Healthy;
        let mut error_message = None;

        // Simulate fetching metrics from service endpoint
        match self.fetch_service_metrics(env, service).await {
            Ok(raw_metrics) => {
                for (key, raw_value) in raw_metrics {
                    match self.parse_metric_value(&raw_value) {
                        Ok(metric_value) => {
                            metrics.insert(key.clone(), metric_value.clone());
                            
                            // Check if metric exceeds thresholds
                            if let Some(threshold_status) = self.check_metric_threshold(&key, &metric_value, env) {
                                if threshold_status == HealthStatus::Critical {
                                    status = HealthStatus::Critical;
                                } else if threshold_status == HealthStatus::Warning && status == HealthStatus::Healthy {
                                    status = HealthStatus::Warning;
                                }
                            }
                        }
                        Err(e) => {
                            eprintln!("Failed to parse metric '{}' with value '{}': {}", key, raw_value, e);
                            status = HealthStatus::Warning;
                            if error_message.is_none() {
                                error_message = Some(format!("Failed to parse metrics: {}", e));
                            }
                        }
                    }
                }
            }
            Err(e) => {
                status = HealthStatus::Critical;
                error_message = Some(e.to_string());
            }
        }

        Ok(HealthCheck {
            environment: env.name.clone(),
            service: service.to_string(),
            status,
            metrics,
            timestamp: chrono::Utc::now(),
            error_message,
        })
    }

    fn parse_metric_value(&self, raw_value: &str) -> Result<MetricValue, HealthError> {
        // Handle empty or whitespace-only values
        let trimmed = raw_value.trim();
        if trimmed.is_empty() {
            return Err(HealthError::ParseError("Empty metric value".to_string()));
        }

        // Try parsing as integer first
        if let Ok(int_val) = trimmed.parse::<i64>() {
            return Ok(MetricValue::Integer(int_val));
        }

        // Try parsing as float
        if let Ok(float_val) = trimmed.parse::<f64>() {
            if float_val.is_finite() {
                return Ok(MetricValue::Float(float_val));
            } else {
                return Err(HealthError::ParseError("Invalid float value (NaN or infinite)".to_string()));
            }
        }

        // Handle boolean values
        match trimmed.to_lowercase().as_str() {
            "true" | "1" | "yes" | "on" => return Ok(MetricValue::Boolean(true)),
            "false" | "0" | "no" | "off" => return Ok(MetricValue::Boolean(false)),
            _ => {}
        }

        // Handle percentage values
        if trimmed.ends_with('%') {
            let percent_str = &trimmed[..trimmed.len() - 1];
            if let Ok(percent_val) = percent_str.parse::<f64>() {
                if percent_val.is_finite() && percent_val >= 0.0 && percent_val <= 100.0 {
                    return Ok(MetricValue::Percentage(percent_val));
                }
            }
            return Err(HealthError::ParseError(format!("Invalid percentage value: {}", raw_value)));
        }

        // Handle duration values (simplified)
        if trimmed.ends_with("ms") {
            let duration_str = &trimmed[..trimmed.len() - 2];
            if let Ok(duration_val) = duration_str.parse::<u64>() {
                return Ok(MetricValue::Duration(std::time::Duration::from_millis(duration_val)));
            }
            return Err(HealthError::ParseError(format!("Invalid duration value: {}", raw_value)));
        }

        // Default to string if nothing else matches
        Ok(MetricValue::String(trimmed.to_string()))
    }

    async fn fetch_service_metrics(&self, _env: &EnvironmentConfig, _service: &str) -> Result<HashMap<String, String>, HealthError> {
        // Simulate fetching metrics from actual service
        // In real implementation, this would make HTTP requests to service endpoints
        let mut metrics = HashMap::new();
        metrics.insert("cpu_usage".to_string(), "45.2%".to_string());
        metrics.insert("memory_usage".to_string(), "78.5%".to_string());
        metrics.insert("response_time".to_string(), "150ms".to_string());
        metrics.insert("error_rate".to_string(), "0.5%".to_string());
        metrics.insert("active_connections".to_string(), "42".to_string());
        metrics.insert("is_healthy".to_string(), "true".to_string());
        
        Ok(metrics)
    }

    fn check_metric_threshold(&self, _metric_name: &str, _value: &MetricValue, _env: &EnvironmentConfig) -> Option<HealthStatus> {
        // Simplified threshold checking - in real implementation would use configured thresholds
        None
    }
}

pub fn format_health_status(status: &HealthStatus) -> String {
    match status {
        HealthStatus::Healthy => "✅ Healthy".to_string(),
        HealthStatus::Warning => "⚠️  Warning".to_string(),
        HealthStatus::Critical => "❌ Critical".to_string(),
        HealthStatus::Unknown => "❓ Unknown".to_string(),
    }
}