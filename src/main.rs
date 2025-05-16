use deployment_health_monitor::{Config, MetricsCollector, HealthChecker};
use std::time::Duration;
use tokio::time::sleep;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("Starting Deployment Health Monitor");
    
    let config = Config::from_file("config.toml").unwrap_or_else(|_| {
        println!("Using default configuration");
        Config::default()
    });
    
    let metrics_collector = MetricsCollector::new(&config);
    let health_checker = HealthChecker::new(
        Duration::from_secs(config.health_check_timeout),
        config.retry_count,
    );
    
    println!("Monitoring {} environments", config.environments.len());
    
    loop {
        // Collect metrics for all environments
        for env in &config.environments {
            println!("Checking health for environment: {}", env.name);
            
            // Perform health checks for all services in the environment
            for service in &env.services {
                let health_status = health_checker.check_health(
                    &service.health_endpoint,
                    &service.name,
                    &env.name,
                ).await;
                
                if health_status.is_healthy {
                    println!("  ✓ {} is healthy ({}ms)", service.name, health_status.response_time_ms);
                } else {
                    println!("  ✗ {} is unhealthy: {:?}", service.name, health_status.error_message);
                }
                
                // Collect additional metrics
                let current_metrics = metrics_collector.collect_metrics(&env.name, &service.name).await;
                println!("    Metrics: CPU: {:.1}%, Memory: {:.1}%, Requests: {}", 
                    current_metrics.cpu_usage, current_metrics.memory_usage, current_metrics.request_count);
            }
        }
        
        println!("Sleeping for {} seconds...", config.check_interval);
        sleep(Duration::from_secs(config.check_interval)).await;
    }
}