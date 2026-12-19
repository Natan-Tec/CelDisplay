//! Error types for CelDisplay

use thiserror::Error;

#[derive(Error, Debug)]
pub enum CelDisplayError {
    #[error("Configuration error: {0}")]
    Config(String),

    #[error("Video capture error: {0}")]
    VideoCapture(String),

    #[error("Video encoding error: {0}")]
    VideoEncoding(String),

    #[error("Network error: {0}")]
    Network(String),

    #[error("WebRTC error: {0}")]
    WebRTC(String),

    #[error("Display server error: {0}")]
    DisplayServer(String),

    #[error("Virtual display error: {0}")]
    VirtualDisplay(String),

    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    #[error("Serialization error: {0}")]
    Serialization(#[from] serde_json::Error),

    #[error("UUID error: {0}")]
    Uuid(#[from] uuid::Error),

    #[error("Generic error: {0}")]
    Generic(#[from] anyhow::Error),
}

pub type Result<T> = std::result::Result<T, CelDisplayError>;
