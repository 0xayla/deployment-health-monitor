use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::time::Duration;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum MetricValue {
    Integer(i64),
    Float(f64),
    String(String),
    Boolean(bool),
    Percentage(f64),
    Duration(Duration),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum MetricType {
    Counter,
    Gauge,
    Histogram,
    Summary,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Metric {
    pub name: String,
    pub value: MetricValue,
    pub metric_type: MetricType,
    pub labels: HashMap<String, String>,
    pub timestamp: chrono::DateTime<chrono::Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MetricThreshold {
    pub metric_name: String,
    pub warning_threshold: Option<MetricValue>,
    pub critical_threshold: Option<MetricValue>,
    pub comparison: ThresholdComparison,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ThresholdComparison {
    GreaterThan,
    LessThan,
    Equal,
    NotEqual,
}

pub struct MetricCollector {
    pub metrics: Vec<Metric>,
    pub thresholds: Vec<MetricThreshold>,
}

impl MetricCollector {
    pub fn new() -> Self {
        Self {
            metrics: Vec::new(),
            thresholds: Vec::new(),
        }
    }

    pub fn add_metric(&mut self, metric: Metric) {
        self.metrics.push(metric);
    }

    pub fn add_threshold(&mut self, threshold: MetricThreshold) {
        self.thresholds.push(threshold);
    }

    pub fn get_metrics_by_name(&self, name: &str) -> Vec<&Metric> {
        self.metrics.iter().filter(|m| m.name == name).collect()
    }

    pub fn get_latest_metric(&self, name: &str) -> Option<&Metric> {
        self.metrics
            .iter()
            .filter(|m| m.name == name)
            .max_by_key(|m| m.timestamp)
    }

    pub fn clear_old_metrics(&mut self, cutoff: chrono::DateTime<chrono::Utc>) {
        self.metrics.retain(|m| m.timestamp > cutoff);
    }
}

impl MetricValue {
    pub fn as_float(&self) -> Option<f64> {
        match self {
            MetricValue::Integer(i) => Some(*i as f64),
            MetricValue::Float(f) => Some(*f),
            MetricValue::Percentage(p) => Some(*p),
            MetricValue::Duration(d) => Some(d.as_secs_f64()),
            MetricValue::Boolean(b) => Some(if *b { 1.0 } else { 0.0 }),
            MetricValue::String(_) => None,
        }
    }

    pub fn as_string(&self) -> String {
        match self {
            MetricValue::Integer(i) => i.to_string(),
            MetricValue::Float(f) => {
                if f.is_finite() {
                    f.to_string()
                } else {
                    "invalid".to_string()
                }
            },
            MetricValue::String(s) => s.clone(),
            MetricValue::Boolean(b) => b.to_string(),
            MetricValue::Percentage(p) => format!("{}%", p),
            MetricValue::Duration(d) => format!("{}ms", d.as_millis()),
        }
    }

    pub fn is_valid(&self) -> bool {
        match self {
            MetricValue::Float(f) => f.is_finite(),
            MetricValue::Percentage(p) => p.is_finite() && *p >= 0.0 && *p <= 100.0,
            _ => true,
        }
    }
}

impl Default for MetricCollector {
    fn default() -> Self {
        Self::new()
    }
}