use std::io;

#[derive(Debug, thiserror::Error)]
pub enum KcsError {
    #[error("I/O error: {0}")]
    Io(#[from] io::Error),
    #[error("File too small: expected at least {expected} bytes, got {actual}")]
    FileTooSmall { expected: usize, actual: usize },
    #[error("Missing required array: {0}")]
    MissingRequiredArray(String),
    #[error("Corrupted .cod file: {0}")]
    CorruptedData(String),
}

pub type KcsResult<T> = Result<T, KcsError>;
