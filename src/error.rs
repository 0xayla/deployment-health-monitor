use std::fmt;
use std::error::Error as StdError;

#[derive(Debug)]
pub enum Error {
    Config(String),
    Network(String),
    Serialization(String),
    Timeout(String),
    InvalidMetric(String),
    EnvironmentError(String),
    AlertError(String),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Config(msg) => write!(f, "Configuration error: {}", msg),
            Error::Network(msg) => write!(f, "Network error: {}", msg),
            Error::Serialization(msg) => write!(f, "Serialization error: {}", msg),
            Error::Timeout(msg) => write!(f, "Timeout error: {}", msg),
            Error::InvalidMetric(msg) => write!(f, "Invalid metric: {}", msg),
            Error::EnvironmentError(msg) => write!(f, "Environment error: {}", msg),
            Error::AlertError(msg) => write!(f, "Alert error: {}", msg),
        }
    }
}

impl StdError for Error {}

pub type Result<T> = std::result::Result<T, Error>;

// Conversion implementations for common error types
impl From<serde_yaml::Error> for Error {
    fn from(err: serde_yaml::Error) -> Self {
        Error::Serialization(err.to_string())
    }
}

impl From<reqwest::Error> for Error {
    fn from(err: reqwest::Error) -> Self {
        if err.is_timeout() {
            Error::Timeout(err.to_string())
        } else {
            Error::Network(err.to_string())
        }
    }
}

impl From<std::io::Error> for Error {
    fn from(err: std::io::Error) -> Self {
        Error::Config(format!("IO error: {}", err))
    }
}