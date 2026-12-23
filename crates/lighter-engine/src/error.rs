use thiserror::Error;

#[derive(Debug, Error)]
pub enum Error {
    #[error("configuration error: {0}")]
    Config(String),
    #[error("http error: {0}")]
    Http(#[from] reqwest::Error),
    #[error("lighter api error (code {code}): {message}")]
    Api { code: i64, message: String },
    #[error("json error: {0}")]
    Json(#[from] serde_json::Error),
    #[error("signing error: {0}")]
    Signer(String),
    #[error("websocket error: {0}")]
    Ws(String),
    #[error("unknown market: {0}")]
    UnknownMarket(String),
    #[error("invalid order: {0}")]
    InvalidOrder(String),
    #[error("execution error: {0}")]
    Execution(String),
}

impl Error {
    /// The API refused the request for rate limiting (HTTP 429 or a "too many requests" body).
    pub fn is_rate_limited(&self) -> bool {
        matches!(self, Error::Api { code, message }
            if *code == 429 || message.to_ascii_lowercase().contains("too many"))
    }
}

pub type Result<T> = std::result::Result<T, Error>;

impl From<lighters::Error> for Error {
    fn from(e: lighters::Error) -> Self {
        Error::Signer(e.to_string())
    }
}
