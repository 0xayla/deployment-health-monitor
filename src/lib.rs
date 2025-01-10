//! Deployment Health Monitor
//!
//! A lightweight tool that monitors application health metrics and deployment status
//! across multiple environments.
//!
//! ## Features
//! 
//! - Multi-environment health tracking
//! - Configurable metric thresholds and alerts
//! - Integration with common deployment tools and monitoring systems

pub mod config;
pub mod monitor;
pub mod metrics;
pub mod alerts;

pub use config::Config;
pub use monitor::HealthMonitor;
pub use metrics::HealthMetrics;
pub use alerts::AlertManager;

/// Result type alias for the application
pub type Result<T> = anyhow::Result<T>;

/// Version information
pub const VERSION: &str = env!("CARGO_PKG_VERSION");