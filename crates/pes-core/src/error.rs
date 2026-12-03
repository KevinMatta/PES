use thiserror::Error;

pub type Result<T> = std::result::Result<T, PesError>;

#[derive(Debug, Error)]
pub enum PesError {
    #[error("io error at {path}: {source}")]
    Io {
        path: String,
        #[source]
        source: std::io::Error,
    },
    #[error("invalid {what} in {path}: {message}")]
    Invalid { what: &'static str, path: String, message: String },
    #[error("{0}")]
    Msg(String),
}

impl PesError {
    pub fn io(path: impl Into<String>, source: std::io::Error) -> Self {
        Self::Io { path: path.into(), source }
    }
    pub fn invalid(what: &'static str, path: impl Into<String>, message: impl ToString) -> Self {
        Self::Invalid { what, path: path.into(), message: message.to_string() }
    }
    pub fn msg(m: impl Into<String>) -> Self {
        Self::Msg(m.into())
    }
}
