use std::collections::HashMap;
use std::time::{SystemTime, UNIX_EPOCH};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HealthMetric {
    pub name: String,
    pub value: f64,
    pub timestamp: u64,
    pub environment: String,
    pub service: String,
    pub tags: HashMap<String, String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum MetricType {
    Counter,
    Gauge,
    Histogram,
    Timer,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MetricDefinition {
    pub name: String,
    pub metric_type: MetricType,
    pub description: String,
    pub unit: Option<String>,
    pub threshold_warning: Option<f64>,
    pub threshold_critical: Option<f64>,
}

pub struct MetricsCollector {
    metrics: Vec<HealthMetric>,
    definitions: HashMap<String, MetricDefinition>,
}

impl MetricsCollector {
    pub fn new() -> Self {
        Self {
            metrics: Vec::new(),
            definitions: HashMap::new(),
        }
    }

    pub fn register_metric(&mut self, definition: MetricDefinition) {
        self.definitions.insert(definition.name.clone(), definition);
    }

    pub fn record_metric(&mut self, metric: HealthMetric) -> Result<(), String> {
        if !self.definitions.contains_key(&metric.name) {
            return Err(format!("Metric '{}' not registered", metric.name));
        }
        
        self.metrics.push(metric);
        Ok(())
    }

    pub fn get_metrics_by_environment(&self, environment: &str) -> Vec<&HealthMetric> {
        self.metrics
            .iter()
            .filter(|m| m.environment == environment)
            .collect()
    }

    pub fn get_latest_metrics(&self, service: &str, environment: &str) -> Vec<&HealthMetric> {
        let mut latest_metrics: HashMap<String, &HealthMetric> = HashMap::new();
        
        for metric in &self.metrics {
            if metric.service == service && metric.environment == environment {
                let key = &metric.name;
                if let Some(existing) = latest_metrics.get(key) {
                    if metric.timestamp > existing.timestamp {
                        latest_metrics.insert(key.clone(), metric);
                    }
                } else {
                    latest_metrics.insert(key.clone(), metric);
                }
            }
        }
        
        latest_metrics.into_values().collect()
    }

    pub fn check_thresholds(&self, metric: &HealthMetric) -> ThresholdStatus {
        if let Some(definition) = self.definitions.get(&metric.name) {
            if let Some(critical) = definition.threshold_critical {
                if metric.value >= critical {
                    return ThresholdStatus::Critical;
                }
            }
            
            if let Some(warning) = definition.threshold_warning {
                if metric.value >= warning {
                    return ThresholdStatus::Warning;
                }
            }
            
            ThresholdStatus::Ok
        } else {
            ThresholdStatus::Unknown
        }
    }

    pub fn get_metric_count(&self) -> usize {
        self.metrics.len()
    }

    pub fn clear_old_metrics(&mut self, max_age_seconds: u64) {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs();
        
        self.metrics.retain(|m| now - m.timestamp <= max_age_seconds);
    }
}

#[derive(Debug, PartialEq)]
pub enum ThresholdStatus {
    Ok,
    Warning,
    Critical,
    Unknown,
}

impl HealthMetric {
    pub fn new(
        name: String,
        value: f64,
        environment: String,
        service: String,
    ) -> Self {
        let timestamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs();
        
        Self {
            name,
            value,
            timestamp,
            environment,
            service,
            tags: HashMap::new(),
        }
    }

    pub fn with_tags(mut self, tags: HashMap<String, String>) -> Self {
        self.tags = tags;
        self
    }

    pub fn add_tag(mut self, key: String, value: String) -> Self {
        self.tags.insert(key, value);
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_metrics_collector_new() {
        let collector = MetricsCollector::new();
        assert_eq!(collector.get_metric_count(), 0);
    }

    #[test]
    fn test_register_and_record_metric() {
        let mut collector = MetricsCollector::new();
        
        let definition = MetricDefinition {
            name: "cpu_usage".to_string(),
            metric_type: MetricType::Gauge,
            description: "CPU usage percentage".to_string(),
            unit: Some("%".to_string()),
            threshold_warning: Some(80.0),
            threshold_critical: Some(95.0),
        };
        
        collector.register_metric(definition);
        
        let metric = HealthMetric::new(
            "cpu_usage".to_string(),
            75.5,
            "production".to_string(),
            "web-server".to_string(),
        );
        
        assert!(collector.record_metric(metric).is_ok());
        assert_eq!(collector.get_metric_count(), 1);
    }

    #[test]
    fn test_threshold_checking() {
        let mut collector = MetricsCollector::new();
        
        let definition = MetricDefinition {
            name: "response_time".to_string(),
            metric_type: MetricType::Timer,
            description: "Response time in milliseconds".to_string(),
            unit: Some("ms".to_string()),
            threshold_warning: Some(500.0),
            threshold_critical: Some(1000.0),
        };
        
        collector.register_metric(definition);
        
        let ok_metric = HealthMetric::new(
            "response_time".to_string(),
            200.0,
            "staging".to_string(),
            "api".to_string(),
        );
        
        let warning_metric = HealthMetric::new(
            "response_time".to_string(),
            750.0,
            "staging".to_string(),
            "api".to_string(),
        );
        
        let critical_metric = HealthMetric::new(
            "response_time".to_string(),
            1200.0,
            "staging".to_string(),
            "api".to_string(),
        );
        
        assert_eq!(collector.check_thresholds(&ok_metric), ThresholdStatus::Ok);
        assert_eq!(collector.check_thresholds(&warning_metric), ThresholdStatus::Warning);
        assert_eq!(collector.check_thresholds(&critical_metric), ThresholdStatus::Critical);
    }
}