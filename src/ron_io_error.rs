use std::io;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum RonIoError {
    #[error("I/O error: {0}")]
    Io(#[from] io::Error),
    #[error("RON deserialize error: {0}")]
    Deserialize(String),
    #[error("RON serialize error: {0}")]
    Serialize(String),
    #[error("Invalid target path for safe write: {0}")]
    InvalidPath(String),
}
