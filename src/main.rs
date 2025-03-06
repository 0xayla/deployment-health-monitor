use clap::{Arg, Command};
use deployment_health_monitor::config::Config;
use deployment_health_monitor::Result;
use log::{error, info};
use std::process;

#[tokio::main]
async fn main() {
    env_logger::init();

    let matches = Command::new("dhm")
        .about("Deployment Health Monitor - Monitor application health across environments")
        .version(env!("CARGO_PKG_VERSION"))
        .author("Your Name <you@example.com>")
        .arg(
            Arg::new("config")
                .short('c')
                .long("config")
                .value_name("FILE")
                .help("Path to configuration file")
                .default_value("config.toml"),
        )
        .arg(
            Arg::new("environment")
                .short('e')
                .long("env")
                .value_name("ENVIRONMENT")
                .help("Target environment to monitor")
                .required(false),
        )
        .arg(
            Arg::new("verbose")
                .short('v')
                .long("verbose")
                .action(clap::ArgAction::Count)
                .help("Increase verbosity level"),
        )
        .get_matches();

    let config_path = matches.get_one::<String>("config").unwrap();
    let environment = matches.get_one::<String>("environment");
    let _verbose = matches.get_count("verbose");

    info!("Starting Deployment Health Monitor");
    info!("Using config file: {}", config_path);

    match run(config_path, environment).await {
        Ok(_) => {
            info!("Monitor completed successfully");
        }
        Err(e) => {
            error!("Monitor failed: {}", e);
            process::exit(1);
        }
    }
}

async fn run(config_path: &str, environment: Option<&String>) -> Result<()> {
    let config = Config::load(config_path)?;
    
    if let Some(env) = environment {
        info!("Monitoring environment: {}", env);
    } else {
        info!("Monitoring all configured environments");
    }

    // TODO: Implement monitoring logic
    info!("Configuration loaded: {} environments configured", config.environments.len());
    
    Ok(())
}