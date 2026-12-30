use thiserror::Error;

#[derive(Debug, Clone, PartialEq, Error)]
pub enum StatisticsError {
    #[error("Invalid parameter for {what}: {value}")]
    InvalidParameter { what: &'static str, value: String },
    #[error("Domain error in {what}: {details}")]
    DomainError {
        what: &'static str,
        details: &'static str,
    },
    #[error("Input data is empty")]
    EmptyInput,
}

pub type Result<T> = std::result::Result<T, StatisticsError>;

impl common::error::ToAppError for StatisticsError {
    fn to_app_error(&self, details: Option<String>) -> common::error::AppError {
        let code = match self {
            Self::InvalidParameter { .. } => "STATISTICS_INVALID_PARAMETER",
            Self::DomainError { .. } => "STATISTICS_DOMAIN_ERROR",
            Self::EmptyInput => "STATISTICS_EMPTY_INPUT",
        };
        common::error::AppError::new(code.into(), self.to_string(), details)
    }
}
