//! Error types for SysML-YAML conversion

use thiserror::Error;

/// Errors that can occur during SysML-YAML conversion
#[derive(Debug, Error)]
pub enum ConversionError {
    #[error("YAML deserialization error: {0}")]
    YamlDeserialize(#[from] serde_saphyr::Error),

    #[error("YAML serialization error: {0}")]
    YamlSerialize(#[from] serde_saphyr::ser::Error),

    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    #[error("Syster interchange error: {0}")]
    Interchange(#[from] syster::interchange::InterchangeError),

    #[error("Validation error: {message}")]
    Validation { message: String },

    #[error("Parse error at line {line}: {message}")]
    Parse { line: usize, message: String },

    #[error("Invalid model structure: {0}")]
    InvalidStructure(String),
}

impl ConversionError {
    pub fn validation(message: impl Into<String>) -> Self {
        Self::Validation {
            message: message.into(),
        }
    }

    pub fn parse(line: usize, message: impl Into<String>) -> Self {
        Self::Parse {
            line,
            message: message.into(),
        }
    }

    pub fn invalid_structure(message: impl Into<String>) -> Self {
        Self::InvalidStructure(message.into())
    }
}

/// Result type for conversion operations
pub type Result<T> = std::result::Result<T, ConversionError>;
