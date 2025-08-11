use std::collections::HashMap;
use serde::{Deserialize, Serialize};
use crate::metrics::MetricValue;
use crate::health::HealthStatus;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum Severity {
    Low,
    Medium,
    High,
    Critical,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Alert {
    pub id: String,
    pub environment: String,
    pub service: String,
    pub severity: Severity,
    pub message: String,
    pub timestamp: chrono::DateTime<chrono::Utc>,
    pub resolved: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AlertRule {
    pub name: String,
    pub metric_name: String,
    pub threshold: f64,
    pub comparison: ComparisonOperator,
    pub severity: Severity,
    pub enabled: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ComparisonOperator {
    GreaterThan,
    LessThan,
    Equal,
    NotEqual,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum NotificationChannel {
    Email { recipients: Vec<String> },
    Webhook { url: String, headers: HashMap<String, String> },
    Slack { webhook_url: String, channel: String },
}

pub struct AlertManager {
    rules: Vec<AlertRule>,
    channels: Vec<NotificationChannel>,
    active_alerts: HashMap<String, Alert>,
}

impl AlertManager {
    pub fn new(rules: Vec<AlertRule>, channels: Vec<NotificationChannel>) -> Self {
        Self {
            rules,
            channels,
            active_alerts: HashMap::new(),
        }
    }

    pub fn evaluate_metrics(&mut self, environment: &str, service: &str, metrics: &HashMap<String, MetricValue>) {
        for rule in &self.rules {
            if !rule.enabled {
                continue;
            }

            if let Some(metric_value) = metrics.get(&rule.metric_name) {
                let value = match metric_value {
                    MetricValue::Gauge(v) => *v,
                    MetricValue::Counter(v) => *v as f64,
                    MetricValue::Histogram { sum, count, .. } => {
                        if *count > 0 {
                            sum / (*count as f64)
                        } else {
                            0.0
                        }
                    }
                };

                let triggered = match rule.comparison {
                    ComparisonOperator::GreaterThan => value > rule.threshold,
                    ComparisonOperator::LessThan => value < rule.threshold,
                    ComparisonOperator::Equal => (value - rule.threshold).abs() < f64::EPSILON,
                    ComparisonOperator::NotEqual => (value - rule.threshold).abs() >= f64::EPSILON,
                };

                let alert_key = format!("{}-{}-{}", environment, service, rule.name);

                if triggered && !self.active_alerts.contains_key(&alert_key) {
                    let alert = Alert {
                        id: alert_key.clone(),
                        environment: environment.to_string(),
                        service: service.to_string(),
                        severity: rule.severity.clone(),
                        message: format!(
                            "Alert '{}' triggered: {} {} {} (current: {})",
                            rule.name, rule.metric_name, 
                            self.comparison_to_string(&rule.comparison),
                            rule.threshold, value
                        ),
                        timestamp: chrono::Utc::now(),
                        resolved: false,
                    };

                    self.active_alerts.insert(alert_key, alert.clone());
                    self.send_notification(&alert);
                } else if !triggered && self.active_alerts.contains_key(&alert_key) {
                    if let Some(mut alert) = self.active_alerts.remove(&alert_key) {
                        alert.resolved = true;
                        alert.message = format!("Alert '{}' resolved", rule.name);
                        self.send_notification(&alert);
                    }
                }
            }
        }
    }

    pub fn evaluate_health(&mut self, environment: &str, service: &str, health: &HealthStatus) {
        let alert_key = format!("{}-{}-health", environment, service);
        
        match health {
            HealthStatus::Unhealthy { reason, .. } => {
                if !self.active_alerts.contains_key(&alert_key) {
                    let alert = Alert {
                        id: alert_key.clone(),
                        environment: environment.to_string(),
                        service: service.to_string(),
                        severity: Severity::Critical,
                        message: format!("Service unhealthy: {}", reason),
                        timestamp: chrono::Utc::now(),
                        resolved: false,
                    };

                    self.active_alerts.insert(alert_key, alert.clone());
                    self.send_notification(&alert);
                }
            }
            HealthStatus::Healthy { .. } => {
                if let Some(mut alert) = self.active_alerts.remove(&alert_key) {
                    alert.resolved = true;
                    alert.message = "Service health restored".to_string();
                    self.send_notification(&alert);
                }
            }
            _ => {}
        }
    }

    pub fn get_active_alerts(&self) -> Vec<&Alert> {
        self.active_alerts.values().collect()
    }

    fn send_notification(&self, alert: &Alert) {
        for channel in &self.channels {
            match channel {
                NotificationChannel::Email { recipients } => {
                    println!("Sending email notification to {:?}: {}", recipients, alert.message);
                }
                NotificationChannel::Webhook { url, .. } => {
                    println!("Sending webhook notification to {}: {}", url, alert.message);
                }
                NotificationChannel::Slack { channel, .. } => {
                    println!("Sending Slack notification to {}: {}", channel, alert.message);
                }
            }
        }
    }

    fn comparison_to_string(&self, op: &ComparisonOperator) -> &str {
        match op {
            ComparisonOperator::GreaterThan => ">",
            ComparisonOperator::LessThan => "<",
            ComparisonOperator::Equal => "==",
            ComparisonOperator::NotEqual => "!=",
        }
    }
}