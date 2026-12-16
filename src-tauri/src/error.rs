use thiserror::Error;

#[derive(Debug, Error)]
pub enum AppError {
    #[error("network error: {0}")]
    Http(String),
    #[error("could not read the weather service response: {0}")]
    Parse(String),
    #[error("not enough data: {0}")]
    NoData(String),
    #[error("local cache error: {0}")]
    Cache(String),
    #[error("unknown beach: {0}")]
    UnknownBeach(String),
}

impl From<reqwest::Error> for AppError {
    fn from(e: reqwest::Error) -> Self {
        AppError::Http(e.without_url().to_string())
    }
}

impl From<rusqlite::Error> for AppError {
    fn from(e: rusqlite::Error) -> Self {
        AppError::Cache(e.to_string())
    }
}

impl From<serde_json::Error> for AppError {
    fn from(e: serde_json::Error) -> Self {
        AppError::Parse(e.to_string())
    }
}
