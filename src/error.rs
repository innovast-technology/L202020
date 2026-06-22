use std::io;
use thiserror::Error;

#[derive(Error, Debug)]
pub enum AppError {
    #[error("display server is not available")]
    DisplayUnavailable,
    #[error("another instance is already running")]
    AlreadyRunning,
    #[error("invalid configuration: {0}")]
    InvalidConfig(String),
    #[error("timer error: {0}")]
    Timer(String),
    #[error("GUI error: {0}")]
    Gui(String),
    #[error("IO error: {0}")]
    Io(#[from] io::Error),
}

pub type Result<T> = std::result::Result<T, AppError>;
