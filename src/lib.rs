//! Deployment Health Monitor
//!
//! A lightweight tool that monitors application health metrics and deployment status
//! across multiple environments.

pub mod cli;
pub mod config;
pub mod monitor;
pub mod metrics;
pub mod environment;

pub use config::Config;
pub use monitor::HealthMonitor;