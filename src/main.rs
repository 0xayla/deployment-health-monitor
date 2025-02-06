use anyhow::Result;
use clap::Parser;
use deployment_health_monitor::cli::Args;
use deployment_health_monitor::monitor::HealthMonitor;
use log::info;

#[tokio::main]
async fn main() -> Result<()> {
    env_logger::init();
    
    let args = Args::parse();
    info!("Starting deployment health monitor with config: {}", args.config);
    
    let monitor = HealthMonitor::new(&args.config).await?;
    monitor.run().await?;
    
    Ok(())
}