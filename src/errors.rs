use thiserror::Error;

#[derive(Error, Debug)]
pub enum GraphError {
    #[error("CSV parsing error: {0}")]
    CsvError(#[from] csv::Error),

    #[error("IO error: {0}")]
    IoError(#[from] std::io::Error),

    #[error("Serialization error: {0}")]
    SerializationError(#[from] serde_json::Error),

    #[error("Graph operation error: {message}")]
    GraphOperationError { message: String },

    #[error("File not found: {path}")]
    FileNotFound { path: String },

    #[error("Invalid column selection: {column}")]
    InvalidColumn { column: String },

    #[error("Network error: {0}")]
    #[allow(dead_code)]
    NetworkError(String),
}

pub type Result<T> = std::result::Result<T, GraphError>;
