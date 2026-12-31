use thiserror::Error;

/// Represents errors encountered while syncing official Blizzard data.
#[derive(Debug, Error)]
pub enum IngestError {
    #[error("HTTP request to {url} failed: {source}")]
    Http {
        url: String,
        #[source]
        source: reqwest::Error,
    },
    #[error("Blizzard returned HTTP status {status} for {url}")]
    UnexpectedStatus { url: String, status: u16 },
    #[error("failed to parse Blizzard JSON from {url}: {source}")]
    JsonParse {
        url: String,
        #[source]
        source: serde_json::Error,
    },
    #[error("failed to parse official HTML from {url}: {message}")]
    HtmlParse { url: String, message: String },
    #[error("Blizzard roster response was empty")]
    EmptyRoster,
    #[error("failed to build HTTP client: {0}")]
    ClientBuild(#[from] reqwest::Error),
}
