use std::time::Duration;
use thiserror::Error;

/// Why a request came to nothing. The texts are fit to show.
#[derive(Clone, Debug, Error, PartialEq, Eq)]
pub enum Error {
    #[error("The server can't be reached.")]
    Unreachable,
    /// The server answers with a certificate this PC doesn't trust. Never a reason to go on.
    #[error("The server's certificate isn't valid, so the connection isn't safe.")]
    BadCertificate,
    #[error("Sign in to continue.")]
    SignedOut,
    /// What the server refused, in its own words.
    #[error("{message}")]
    Refused {
        code: String,
        message: String,
        retry_after: Option<Duration>,
    },
    #[error("There is no Last Media Server at this address.")]
    NotAServer,
    #[error("The server sent an answer this app can't read.")]
    Unreadable,
}

impl Error {
    /// Whether the same request may work later without anyone doing something about it.
    pub fn is_connection(&self) -> bool {
        matches!(self, Self::Unreachable)
    }
}
