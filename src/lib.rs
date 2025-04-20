//! Deployment Health Monitor
//!
//! A lightweight tool that monitors application health metrics and deployment status
//! across multiple environments.

pub mod config;
pub mod metrics;

use std::error::Error;
use std::fmt;

/// Main error type for the deployment health monitor
#[derive(Debug)]
pub enum MonitorError {
    ConfigError(String),
    MetricsError(String),
    NetworkError(String),
    ValidationError(String),
}

impl fmt::Display for MonitorError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            MonitorError::ConfigError(msg) => write!(f, "Configuration error: {}", msg),
            MonitorError::MetricsError(msg) => write!(f, "Metrics error: {}", msg),
            MonitorError::NetworkError(msg) => write!(f, "Network error: {}", msg),
            MonitorError::ValidationError(msg) => write!(f, "Validation error: {}", msg),
        }
    }
}

impl Error for MonitorError {}

/// Result type alias for monitor operations
pub type MonitorResult<T> = Result<T, MonitorError>;

/// Main monitor struct that coordinates health checking across environments
pub struct HealthMonitor {
    config: config::MonitorConfig,
    metrics_collector: metrics::MetricsCollector,
}

impl HealthMonitor {
    /// Create a new health monitor with the given configuration
    pub fn new(config: config::MonitorConfig) -> Self {
        Self {
            config,
            metrics_collector: metrics::MetricsCollector::new(),
        }
    }

    /// Initialize the monitor with default metric definitions
    pub fn initialize(&mut self) -> MonitorResult<()> {
        // Register common health metrics
        self.register_default_metrics()?;
        Ok(())
    }

    /// Register default metric definitions for common health indicators
    fn register_default_metrics(&mut self) -> MonitorResult<()> {
        let default_metrics = vec![
            metrics::MetricDefinition {
                name: "cpu_usage".to_string(),
                metric_type: metrics::MetricType::Gauge,
                description: "CPU usage percentage".to_string(),
                unit: Some("%".to_string()),
                threshold_warning: Some(80.0),
                threshold_critical: Some(95.0),
            },
            metrics::MetricDefinition {
                name: "memory_usage".to_string(),
                metric_type: metrics::MetricType::Gauge,
                description: "Memory usage percentage".to_string(),
                unit: Some("%".to_string()),
                threshold_warning: Some(85.0),
                threshold_critical: Some(95.0),
            },
            metrics::MetricDefinition {
                name: "response_time".to_string(),
                metric_type: metrics::MetricType::Timer,
                description: "HTTP response time".to_string(),
                unit: Some("ms".to_string()),
                threshold_warning: Some(500.0),
                threshold_critical: Some(1000.0),
            },
            metrics::MetricDefinition {
                name: "error_rate".to_string(),
                metric_type: metrics::MetricType::Gauge,
                description: "Error rate percentage".to_string(),
                unit: Some("%".to_string()),
                threshold_warning: Some(5.0),
                threshold_critical: Some(10.0),
            },
        ];

        for metric_def in default_metrics {
            self.metrics_collector.register_metric(metric_def);
        }

        Ok(())
    }

    /// Get reference to the metrics collector
    pub fn metrics_collector(&self) -> &metrics::MetricsCollector {
        &self.metrics_collector
    }

    /// Get mutable reference to the metrics collector
    pub fn metrics_collector_mut(&mut self) -> &mut metrics::MetricsCollector {
        &mut self.metrics_collector
    }

    /// Get reference to the configuration
    pub fn config(&self) -> &config::MonitorConfig {
        &self.config
    }
}