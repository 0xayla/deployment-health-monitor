use std::collections::HashMap;
use serde::{Deserialize, Serialize};
use crate::config::Config;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Environment {
    pub name: String,
    pub url: String,
    pub health_endpoint: String,
    pub deployment_endpoint: Option<String>,
    pub tags: Vec<String>,
    pub timeout_ms: u64,
}

impl Environment {
    pub fn new(name: String, url: String) -> Self {
        Self {
            name,
            url: url.clone(),
            health_endpoint: format!("{}/health", url),
            deployment_endpoint: None,
            tags: Vec::new(),
            timeout_ms: 5000,
        }
    }

    pub fn with_health_endpoint(mut self, endpoint: String) -> Self {
        self.health_endpoint = endpoint;
        self
    }

    pub fn with_deployment_endpoint(mut self, endpoint: String) -> Self {
        self.deployment_endpoint = Some(endpoint);
        self
    }

    pub fn with_tags(mut self, tags: Vec<String>) -> Self {
        self.tags = tags;
        self
    }

    pub fn with_timeout(mut self, timeout_ms: u64) -> Self {
        self.timeout_ms = timeout_ms;
        self
    }

    pub fn has_tag(&self, tag: &str) -> bool {
        self.tags.iter().any(|t| t == tag)
    }
}

#[derive(Debug)]
pub struct EnvironmentManager {
    environments: HashMap<String, Environment>,
}

impl EnvironmentManager {
    pub fn new() -> Self {
        Self {
            environments: HashMap::new(),
        }
    }

    pub fn from_config(config: &Config) -> Self {
        let mut manager = Self::new();
        
        for env_config in &config.environments {
            let environment = Environment {
                name: env_config.name.clone(),
                url: env_config.url.clone(),
                health_endpoint: env_config.health_endpoint.clone()
                    .unwrap_or_else(|| format!("{}/health", env_config.url)),
                deployment_endpoint: env_config.deployment_endpoint.clone(),
                tags: env_config.tags.clone().unwrap_or_default(),
                timeout_ms: env_config.timeout_ms.unwrap_or(5000),
            };
            manager.add_environment(environment);
        }
        
        manager
    }

    pub fn add_environment(&mut self, environment: Environment) {
        self.environments.insert(environment.name.clone(), environment);
    }

    pub fn remove_environment(&mut self, name: &str) -> Option<Environment> {
        self.environments.remove(name)
    }

    pub fn get_environment(&self, name: &str) -> Option<&Environment> {
        self.environments.get(name)
    }

    pub fn get_all_environments(&self) -> Vec<&Environment> {
        self.environments.values().collect()
    }

    pub fn get_environments_by_tag(&self, tag: &str) -> Vec<&Environment> {
        self.environments
            .values()
            .filter(|env| env.has_tag(tag))
            .collect()
    }

    pub fn get_environment_names(&self) -> Vec<String> {
        self.environments.keys().cloned().collect()
    }

    pub fn count(&self) -> usize {
        self.environments.len()
    }

    pub fn is_empty(&self) -> bool {
        self.environments.is_empty()
    }
}

impl Default for EnvironmentManager {
    fn default() -> Self {
        Self::new()
    }
}