//! The error type for everything in this crate.

use std::fmt;

#[derive(Debug)]
pub enum Error {
    /// Asking failed: the server is down, stuck or replied with an error, or
    /// the answer was cut off. The `rusticpie::Error` says which.
    Request(rusticpie::Error),
    /// The schema has a mistake. The message says where.
    Schema(String),
    /// The answer isn't JSON, or doesn't fit the type.
    Answer(String),
}

/// Lets `?` turn the client's errors into this one.
impl From<rusticpie::Error> for Error {
    fn from(error: rusticpie::Error) -> Self {
        Error::Request(error)
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Error::Request(error) => write!(f, "{error}"),
            Error::Schema(message) | Error::Answer(message) => f.write_str(message),
        }
    }
}

impl std::error::Error for Error {}
